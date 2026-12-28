use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub const MAX_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    Unsupported,
    TooLarge,
    LineEnding,
    Conflict,
    Io(String),
}

impl From<io::Error> for FileError {
    fn from(value: io::Error) -> Self {
        Self::Io(value.to_string())
    }
}

pub fn read(path: &Path) -> Result<String, FileError> {
    let meta = fs::metadata(path)?;
    if !meta.is_file() {
        return Err(FileError::Unsupported);
    }
    if meta.len() > MAX_BYTES {
        return Err(FileError::TooLarge);
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    fs::File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(FileError::TooLarge);
    }
    if bytes.contains(&0) {
        return Err(FileError::Unsupported);
    }
    let source = String::from_utf8(bytes).map_err(|_| FileError::Unsupported)?;
    if source.contains('\r') {
        let rest = source.replace("\r\n", "");
        if rest.contains(['\r', '\n']) {
            return Err(FileError::LineEnding);
        }
    }
    Ok(source)
}

pub fn save(path: &Path, text: &str, original: Option<&str>) -> Result<(), FileError> {
    if text.len() as u64 > MAX_BYTES {
        return Err(FileError::TooLarge);
    }
    if text.contains('\0') {
        return Err(FileError::Unsupported);
    }
    let dir = path.parent().ok_or(FileError::Unsupported)?;
    let mut temp = NamedTempFile::new_in(dir)?;
    temp.write_all(text.as_bytes())?;
    if let Some(original) = original {
        let meta = fs::symlink_metadata(path).map_err(|_| FileError::Conflict)?;
        if !meta.is_file() || meta.permissions().readonly() || read(path).as_deref() != Ok(original)
        {
            return Err(FileError::Conflict);
        }
        temp.as_file().set_permissions(meta.permissions())?;
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|e| e.error)?;
    } else {
        temp.as_file().sync_all()?;
        temp.persist_noclobber(path).map_err(|e| {
            if e.error.kind() == io::ErrorKind::AlreadyExists {
                FileError::Conflict
            } else {
                e.error.into()
            }
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_clobbers_a_new_or_changed_file() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("код.rs");
        assert_eq!(save(&path, "один\r\n", None), Ok(()));
        assert_eq!(save(&path, "два", None), Err(FileError::Conflict));
        assert_eq!(save(&path, "два", Some("один\r\n")), Ok(()));
        fs::write(&path, "external")?;
        assert_eq!(save(&path, "три", Some("два")), Err(FileError::Conflict));
        assert_eq!(fs::read_to_string(path)?, "external");
        Ok(())
    }
    #[test]
    fn rejects_binary_and_oversize() -> io::Result<()> {
        let mut f = NamedTempFile::new()?;
        f.write_all(&[65, 0])?;
        assert_eq!(read(f.path()), Err(FileError::Unsupported));
        f.as_file().set_len(MAX_BYTES + 1)?;
        assert_eq!(read(f.path()), Err(FileError::TooLarge));
        Ok(())
    }
}
