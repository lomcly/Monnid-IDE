use iced::widget::text_editor::{Action, Content, Cursor, Edit, Position};
use monnid_editor::History;
use std::{path::PathBuf, sync::Arc};

pub struct Document {
    pub path: Option<PathBuf>,
    pub original: Option<Arc<str>>,
    pub content: Content<crate::ui::gutter::Pass>,
    pub history: History<Cursor>,
    pub crlf: bool,
    bom: bool,
}

impl Document {
    pub fn new(path: Option<PathBuf>, raw: String) -> Self {
        let bom = raw.starts_with('\u{feff}');
        let source = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let crlf = source.contains("\r\n") && !source.replace("\r\n", "").contains('\n');
        let source = source.replace("\r\n", "\n");
        Self {
            content: Content::with_text(&source),
            history: History::new(&source),
            original: path.as_ref().map(|_| Arc::from(raw)),
            path,
            crlf,
            bom,
        }
    }

    pub fn encoded(&self) -> String {
        let mut text = self.history.text();
        if self.crlf {
            text = text.replace('\n', "\r\n");
        }
        if self.bom {
            text.insert(0, '\u{feff}');
        }
        text
    }

    fn byte_len(&self) -> usize {
        self.history.bytes()
            + usize::from(self.bom) * 3
            + usize::from(self.crlf) * (self.history.lines() - 1)
    }
    pub fn fits_edit(&self, action: &Action) -> bool {
        let extra = match action {
            Action::Edit(Edit::Paste(s)) => {
                s.len() + usize::from(self.crlf) * s.matches('\n').count()
            }
            Action::Edit(Edit::Insert(ch)) => ch.len_utf8(),
            Action::Edit(Edit::Enter) => {
                2 + self
                    .content
                    .line(self.content.cursor().position.line)
                    .map_or(0, |l| l.text.len() - l.text.trim_start().len())
            }
            Action::Edit(Edit::Indent) => {
                4 * (1 + self
                    .content
                    .cursor()
                    .selection
                    .map_or(0, |s| s.line.abs_diff(self.content.cursor().position.line)))
            }
            _ => return true,
        };
        self.byte_len()
            .saturating_sub(self.content.selection().map_or(0, |s| s.len()))
            .saturating_add(extra)
            <= monnid_core::files::MAX_BYTES as usize
    }
    pub fn fits_replacement(&self, q: &str, value: &str, all: bool) -> bool {
        if value.len() <= q.len() {
            return true;
        }
        let n = if all {
            self.history.text().matches(q).count()
        } else {
            1
        };
        self.byte_len()
            .saturating_add(n.saturating_mul(value.len() - q.len()))
            <= monnid_core::files::MAX_BYTES as usize
    }

    pub fn perform(&mut self, action: Action) {
        if !action.is_edit() {
            self.content.perform(action);
            return;
        }
        let before = self.content.cursor();
        let pos = before.position.line;
        let sel = before.selection.map_or(pos, |v| v.line);
        let first = pos.min(sel).saturating_sub(1);
        let old_len = self.history.lines();
        let end = (pos.max(sel) + 2).min(old_len);
        let action = match action {
            Action::Edit(Edit::Paste(value)) if value.contains('\r') => Action::Edit(Edit::Paste(
                Arc::new(value.replace("\r\n", "\n").replace('\r', "\n")),
            )),
            other => other,
        };
        self.content.perform(action);
        let len = self.content.line_count();
        let stop = len.saturating_sub(old_len - end);
        let mut fragment = String::new();
        for i in first..stop {
            if let Some(line) = self.content.line(i) {
                fragment.push_str(&line.text);
            }
            if i + 1 < len {
                fragment.push('\n')
            }
        }
        self.history.replace_lines(first, end, &fragment, before);
    }

    pub fn undo(&mut self, redo: bool) {
        if let Some(cursor) = self.history.travel(redo, self.content.cursor()) {
            self.content = Content::with_text(&self.history.text());
            self.content.move_to(cursor);
        }
    }

    pub fn goto(&mut self, line: usize) {
        let line = line.min(self.content.line_count().saturating_sub(1));
        self.content.perform(Action::Move(
            iced::widget::text_editor::Motion::DocumentStart,
        ));
        self.content.move_to(Cursor {
            position: Position { line, column: 0 },
            selection: None,
        });
    }

    pub fn find(&mut self, q: &str) -> bool {
        let text = self.history.text();
        let p = self.content.cursor().position;
        let from = text
            .split_inclusive('\n')
            .take(p.line)
            .map(str::len)
            .sum::<usize>()
            + p.column;
        let Some((a, b)) = monnid_editor::find(&text, q, from) else {
            return false;
        };
        let position = |i: usize| Position {
            line: text[..i].bytes().filter(|&c| c == b'\n').count(),
            column: text[..i].rsplit('\n').next().map_or(0, str::len),
        };
        self.content.move_to(Cursor {
            position: position(b),
            selection: Some(position(a)),
        });
        true
    }

    pub fn replace_all(&mut self, q: &str, value: &str) -> bool {
        if q.is_empty() {
            return false;
        }
        let old = self.history.text();
        let text = old.replace(q, value);
        if text == old {
            return false;
        }
        self.history
            .replace_lines(0, self.history.lines(), &text, self.content.cursor());
        self.content = Content::with_text(&text);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_undo_and_crlf() {
        let mut doc = Document::new(None, "\u{feff}a\r\nб\r\n".into());
        assert_eq!(doc.content.text(), "a\nб\n");
        doc.goto(1);
        doc.perform(Action::Edit(Edit::Insert('Я')));
        assert_eq!(doc.encoded(), "\u{feff}a\r\nЯб\r\n");
        doc.perform(Action::Edit(Edit::Enter));
        assert_eq!(doc.history.text(), doc.content.text());
        doc.undo(false);
        doc.undo(false);
        assert_eq!(doc.encoded(), "\u{feff}a\r\nб\r\n");
        assert!(!doc.history.dirty());
    }
    #[test]
    fn selection_paste_and_replace() {
        let mut doc = Document::new(None, "один\nдва\nтри\nfoo\n".into());
        assert!(doc.find("два"));
        assert_eq!(doc.content.selection().as_deref(), Some("два"));
        doc.perform(Action::Edit(Edit::Paste(Arc::new("2\r\n3".into()))));
        assert_eq!(doc.history.text(), doc.content.text());
        assert!(doc.replace_all("три", "три!"));
        doc.undo(false);
        assert!(!doc.encoded().contains('!'));
        doc.perform(Action::SelectAll);
        doc.perform(Action::Edit(Edit::Backspace));
        assert_eq!(doc.history.text(), "");
    }
}
