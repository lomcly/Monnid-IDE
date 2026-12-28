use ropey::Rope;
use std::collections::VecDeque;

struct Snapshot<C> {
    text: Rope,
    cursor: C,
    revision: u64,
}

pub struct History<C> {
    text: Rope,
    back: VecDeque<Snapshot<C>>,
    forward: Vec<Snapshot<C>>,
    revision: u64,
    next: u64,
    saved: u64,
}

impl<C> History<C> {
    pub fn new(text: &str) -> Self {
        Self {
            text: Rope::from_str(text),
            back: VecDeque::new(),
            forward: Vec::new(),
            revision: 0,
            next: 1,
            saved: 0,
        }
    }
    /// Cheap, immutable snapshot for a background language server.
    pub fn snapshot(&self) -> Rope {
        self.text.clone()
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn dirty(&self) -> bool {
        self.revision != self.saved
    }
    pub fn mark_saved(&mut self) {
        self.saved = self.revision;
    }
    pub fn text(&self) -> String {
        self.text.to_string()
    }
    pub fn bytes(&self) -> usize {
        self.text.len_bytes()
    }
    pub fn lines(&self) -> usize {
        self.text.len_lines()
    }
    pub fn replace_lines(&mut self, start: usize, end: usize, value: &str, cursor: C) {
        let from = self.text.line_to_char(start);
        let to = self.text.line_to_char(end);
        if self.text.slice(from..to) == value {
            return;
        }
        if self.back.len() == 256 {
            self.back.pop_front();
        }
        self.back.push_back(Snapshot {
            text: self.text.clone(),
            cursor,
            revision: self.revision,
        });
        self.forward.clear();
        self.text.remove(from..to);
        self.text.insert(from, value);
        self.revision = self.next;
        self.next += 1;
    }
    pub fn travel(&mut self, redo: bool, cursor: C) -> Option<C> {
        let target = if redo {
            self.forward.pop()?
        } else {
            self.back.pop_back()?
        };
        let old = Snapshot {
            text: std::mem::replace(&mut self.text, target.text),
            cursor,
            revision: self.revision,
        };
        if redo {
            self.back.push_back(old)
        } else {
            self.forward.push(old)
        }
        self.revision = target.revision;
        Some(target.cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revisions_survive_undo_redo_and_branching() {
        let mut h = History::new("а\nб\n");
        h.replace_lines(1, 2, "в\nг\n", 1);
        assert_eq!(h.text(), "а\nв\nг\n");
        h.mark_saved();
        assert_eq!(h.travel(false, 2), Some(1));
        assert!(h.dirty());
        assert_eq!(h.travel(true, 1), Some(2));
        assert!(!h.dirty());
        h.travel(false, 2);
        h.replace_lines(0, 1, "д\n", 1);
        assert_eq!(h.travel(true, 1), None);
        assert!(h.dirty());
    }
}
