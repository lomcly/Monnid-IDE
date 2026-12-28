use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub directory: bool,
}

pub fn list(path: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(path)? {
        let item = item?;
        let kind = item.file_type()?;
        if item.file_name() == ".git" || !(kind.is_file() || kind.is_dir()) {
            continue;
        }
        entries.push(Entry {
            path: item.path(),
            directory: kind.is_dir(),
        });
    }
    entries.sort_by_cached_key(|e| (!e.directory, name(&e.path).to_lowercase()));
    Ok(entries)
}

pub fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

pub fn create_folder(parent: &Path, child: &str) -> io::Result<PathBuf> {
    let path = Path::new(child);
    if !matches!(
        path.components().next(),
        Some(std::path::Component::Normal(_))
    ) || path.file_name() != Some(child.as_ref())
        || child.contains(['/', '\\'])
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let dest = parent.join(path);
    fs::create_dir(&dest)?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_creates_new_direct_children() -> io::Result<()> {
        let d = tempfile::tempdir()?;
        for bad in ["..", ".", "", "a/b", "/root", "a\\b"] {
            assert!(create_folder(d.path(), bad).is_err());
        }
        let sub = create_folder(d.path(), "Мой проект")?;
        assert!(sub.is_dir());
        assert!(create_folder(d.path(), "Мой проект").is_err());
        Ok(())
    }
}
