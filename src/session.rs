use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub recent: Vec<PathBuf>,
    pub light: bool,
    pub language: Option<String>,
    pub font: u16,
    pub zoom: u16,
    pub sidebar: u16,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            recent: vec![],
            light: false,
            language: None,
            font: 16,
            zoom: 100,
            sidebar: 248,
        }
    }
}
impl Session {
    fn path() -> Option<PathBuf> {
        Some(
            ProjectDirs::from("dev", "Monnid", "Monnid")?
                .config_dir()
                .join("session.json"),
        )
    }
    pub fn load() -> Self {
        let mut s: Self = Self::path()
            .and_then(|p| fs::read(p).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        s.zoom = s.zoom.clamp(85, 140);
        s.font = s.font.clamp(10, 32);
        s.sidebar = s.sidebar.clamp(160, 420);
        s.recent.truncate(6);
        s
    }
    pub fn save(&self) -> io::Result<()> {
        let Some(path) = Self::path() else {
            return Ok(());
        };
        let Some(dir) = path.parent() else {
            return Ok(());
        };
        fs::create_dir_all(dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(&mut tmp, self)?;
        tmp.as_file().sync_all()?;
        tmp.persist(path)?;
        Ok(())
    }
}
