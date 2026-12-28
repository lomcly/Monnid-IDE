use crate::files;
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Debug, Clone)]
pub struct Hit {
    pub path: PathBuf,
    pub line: usize,
    pub snippet: String,
}

pub fn search(root: &Path, query: &str, cancel: &AtomicBool) -> Vec<Hit> {
    let mut hits = Vec::new();
    if query.is_empty() {
        return hits;
    }
    let walker = ignore::WalkBuilder::new(root)
        .require_git(false)
        .max_filesize(Some(files::MAX_BYTES))
        .filter_entry(|e| {
            !matches!(
                e.file_name().to_str(),
                Some("target" | "node_modules" | ".git")
            )
        })
        .build();
    for entry in walker.flatten() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }
        let Ok(src) = files::read(entry.path()) else {
            continue;
        };
        for (line, value) in src.lines().enumerate() {
            if value.contains(query) {
                hits.push(Hit {
                    path: entry.path().to_owned(),
                    line,
                    snippet: value.trim().chars().take(90).collect(),
                });
                if hits.len() == 200 {
                    return hits;
                }
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_ignored_and_stops_on_cancel() -> std::io::Result<()> {
        let root = tempfile::tempdir()?;
        std::fs::write(root.path().join(".gitignore"), "b.txt")?;
        for f in ["a.txt", "b.txt"] {
            std::fs::write(root.path().join(f), "x\nПривет")?;
        }
        let cancel = AtomicBool::new(false);
        let hits = search(root.path(), "Привет", &cancel);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 1);
        cancel.store(true, Ordering::Relaxed);
        assert!(search(root.path(), "Привет", &cancel).is_empty());
        Ok(())
    }
}
