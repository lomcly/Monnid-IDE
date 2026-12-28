use iced::{Color, advanced::text::Highlighter, color};
use std::{collections::HashMap, ops::Range, sync::LazyLock};
use two_face::re_exports::syntect::{
    easy::ScopeRangeIterator,
    parsing::{ParseState, Scope, ScopeStack, SyntaxSet},
};

static GRAMMARS: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_no_newlines);
const STRIDE: usize = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Comment,
    String,
    Keyword,
    Number,
    Type,
    Function,
    Field,
    Variable,
    Special,
    Parameter,
    Namespace,
}
impl Kind {
    pub fn color(self, light: bool) -> Color {
        let (night, day) = match self {
            Self::Comment => (color!(0x6A9955), color!(0x008000)),
            Self::String => (color!(0xCE9178), color!(0xA31515)),
            Self::Keyword => (color!(0x569CD6), color!(0x0000FF)),
            Self::Number => (color!(0xB5CEA8), color!(0x098658)),
            Self::Type => (color!(0x4EC9B0), color!(0x267F99)),
            Self::Function => (color!(0xDCDCAA), color!(0x795E26)),
            Self::Field => (color!(0x9CDCFE), color!(0x001080)),
            Self::Variable => (color!(0x4FC1FF), color!(0x0070C1)),
            Self::Parameter => (color!(0x9CDCFE), color!(0x001080)),
            Self::Namespace => (color!(0x4EC9B0), color!(0x267F99)),
            Self::Special => (color!(0xC586C0), color!(0xAF00DB)),
        };
        if light { day } else { night }
    }
}

fn classify(scope: Scope) -> Option<Kind> {
    let s = scope.to_string();
    let s = s.as_str();
    if s.starts_with("comment") {
        Some(Kind::Comment)
    } else if s.starts_with("string") {
        Some(Kind::String)
    } else if s.starts_with("constant.numeric") {
        Some(Kind::Number)
    } else if s.starts_with("constant.")
        || s.starts_with("entity.name.tag")
        || s.contains("annotation")
    {
        Some(Kind::Special)
    } else if s.starts_with("entity.name.function")
        || s.starts_with("support.function")
        || s.starts_with("variable.function")
    {
        Some(Kind::Function)
    } else if s.contains("field") || s.contains("property") || s.contains("variable.other.member") {
        Some(Kind::Field)
    } else if s.starts_with("variable.") {
        Some(Kind::Variable)
    } else if s.starts_with("entity.name.type")
        || s.starts_with("support.type")
        || s.starts_with("entity.name.class")
    {
        Some(Kind::Type)
    } else if s.starts_with("storage.")
        || s.starts_with("keyword.") && !s.starts_with("keyword.operator")
    {
        Some(Kind::Keyword)
    } else {
        None
    }
}

pub struct Syntax {
    state: (ParseState, ScopeStack),
    snapshots: Vec<(ParseState, ScopeStack)>,
    kinds: HashMap<Scope, Option<Kind>>,
    line: usize,
    fields: bool,
    semantic: std::sync::Arc<crate::analysis::Tokens>,
}
impl Highlighter for Syntax {
    type Settings = (String, bool, std::sync::Arc<crate::analysis::Tokens>);
    type Highlight = Kind;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Kind)>;
    fn new((ext, _, semantic): &Self::Settings) -> Self {
        let grammar = GRAMMARS
            .find_syntax_by_token(ext)
            .unwrap_or_else(|| GRAMMARS.find_syntax_plain_text());
        let state = (ParseState::new(grammar), ScopeStack::new());
        Self {
            semantic: semantic.clone(),
            snapshots: vec![state.clone()],
            state,
            kinds: HashMap::new(),
            line: 0,
            fields: matches!(
                ext.as_str(),
                "rs" | "js"
                    | "jsx"
                    | "ts"
                    | "tsx"
                    | "py"
                    | "go"
                    | "java"
                    | "cs"
                    | "cpp"
                    | "c"
                    | "kt"
                    | "swift"
            ),
        }
    }
    fn update(&mut self, settings: &Self::Settings) {
        *self = Self::new(settings)
    }
    fn current_line(&self) -> usize {
        self.line
    }
    fn change_line(&mut self, line: usize) {
        let i = (line / STRIDE).min(self.snapshots.len() - 1);
        self.state = self.snapshots[i].clone();
        self.snapshots.truncate(i + 1);
        self.line = i * STRIDE;
    }
    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let mut spans = Vec::new();
        let (parser, stack) = &mut self.state;
        let ops = parser.parse_line(line, &GRAMMARS).unwrap_or_default();
        for (range, op) in ScopeRangeIterator::new(&ops, line) {
            let _ = stack.apply(op);
            if range.is_empty() {
                continue;
            }
            let kind = stack
                .scopes
                .iter()
                .rev()
                .find_map(|s| *self.kinds.entry(*s).or_insert_with(|| classify(*s)));
            if self.fields && matches!(kind, None | Some(Kind::Variable | Kind::Field)) {
                let mut word = None;
                for (offset, c) in line[range.clone()]
                    .char_indices()
                    .chain(std::iter::once((range.len(), ' ')))
                {
                    let i = range.start + offset;
                    if c == '_' || c.is_alphanumeric() {
                        word.get_or_insert(i);
                    } else if let Some(start) = word.take() {
                        let after = line[i..].trim_start();
                        let member = line[..start].trim_end().ends_with('.');
                        let role = if after.starts_with('(') || after.starts_with("!(") {
                            Some(Kind::Function)
                        } else if member || after.starts_with(':') && !after.starts_with("::") {
                            Some(Kind::Field)
                        } else if line[start..i].starts_with(char::is_uppercase) {
                            Some(Kind::Type)
                        } else {
                            kind
                        };
                        if let Some(role) = role {
                            spans.push((start..i, role))
                        }
                    }
                }
            } else if let Some(kind) = kind {
                spans.push((range, kind))
            }
        }
        if let Some(tokens) = self.semantic.get(&self.line) {
            let mut merged = Vec::new();
            let mut i = 0;
            for (span, kind) in spans {
                let mut start = span.start;
                while i < tokens.len() && tokens[i].0.end <= start {
                    i += 1
                }
                for (range, _) in tokens[i..].iter().take_while(|t| t.0.start < span.end) {
                    if start < range.start {
                        merged.push((start..range.start, kind))
                    }
                    start = start.max(range.end);
                }
                if start < span.end {
                    merged.push((start..span.end, kind))
                }
            }
            merged.extend(
                tokens
                    .iter()
                    .filter(|(r, _)| line.get(r.clone()).is_some())
                    .cloned(),
            );
            merged.sort_by_key(|(r, _)| r.start);
            spans = merged;
        }
        self.line += 1;
        if self.line.is_multiple_of(STRIDE) {
            self.snapshots.push(self.state.clone())
        }
        spans.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn members_and_methods_are_distinct() {
        let mut h = Syntax::new(&("rs".into(), false, Default::default()));
        let s = "let name = user.profile.name.trim();";
        let tokens: Vec<_> = h.highlight_line(s).map(|(r, k)| (&s[r], k)).collect();
        assert!(tokens.contains(&("profile", Kind::Field)), "{tokens:?}");
        assert!(tokens.contains(&("trim", Kind::Function)), "{tokens:?}");
        let s = "let s = \"a.b\"; // foo.bar";
        assert!(h.highlight_line(s).all(|(_, k)| k != Kind::Field));
    }
    #[test]
    fn restores_multiline_comments() {
        let mut h = Syntax::new(&("rs".into(), false, Default::default()));
        for _ in 0..47 {
            drop(h.highlight_line(""))
        }
        drop(h.highlight_line("/*"));
        drop(h.highlight_line("*/"));
        h.change_line(48);
        assert!(
            h.highlight_line("object.field")
                .any(|(_, k)| k == Kind::Comment)
        )
    }
}
