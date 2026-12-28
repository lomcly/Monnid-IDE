mod history;
pub use history::History;
pub use ropey::Rope;

pub fn find(text: &str, query: &str, from: usize) -> Option<(usize, usize)> {
    if query.is_empty() {
        return None;
    }
    let at = text
        .get(from..)
        .and_then(|s| s.find(query))
        .map(|i| from + i)
        .or_else(|| text.find(query))?;
    Some((at, at + query.len()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn search_wraps_with_unicode() {
        assert_eq!(super::find("я я", "я", 2), Some((3, 5)));
        assert_eq!(super::find("я я", "я", 5), Some((0, 2)));
        assert_eq!(super::find("я", "", 0), None);
    }
}
