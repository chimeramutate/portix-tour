//! The tours already shown, one id per line in a file the app chooses.

use std::collections::HashSet;
use std::io::Write;
use std::path::PathBuf;

pub struct Seen {
    path: PathBuf,
    ids: HashSet<String>,
}

impl Seen {
    /// What `path` lists; a file that is missing or unreadable lists nothing.
    pub fn load(path: impl Into<PathBuf>) -> Seen {
        let path = path.into();
        let ids = std::fs::read_to_string(&path).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect();
        Seen { path, ids }
    }

    pub fn contains(&self, id: &str) -> bool {
        self.ids.contains(id)
    }

    /// Notes `id` as shown, in memory even when the file cannot be written.
    pub fn mark(&mut self, id: &str) -> Result<(), String> {
        if !self.ids.insert(id.to_owned()) {
            return Ok(());
        }
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&self.path).map_err(|e| e.to_string())?;
        writeln!(f, "{id}").map_err(|e| e.to_string())
    }

    /// Forgets every tour, so each shows again.
    pub fn clear(&mut self) -> Result<(), String> {
        self.ids.clear();
        match std::fs::remove_file(&self.path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("portix-tour-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn missing_file_means_nothing_seen() {
        let s = Seen::load(tmp("a").join("seen"));
        assert!(!s.contains("gallery"));
    }

    #[test]
    fn marked_ids_survive_a_reload() {
        let p = tmp("b").join("seen");
        Seen::load(&p).mark("gallery").unwrap();
        let s = Seen::load(&p);
        assert!(s.contains("gallery") && !s.contains("files"));
    }

    #[test]
    fn clear_forgets_everything() {
        let p = tmp("c").join("seen");
        let mut s = Seen::load(&p);
        s.mark("x").unwrap();
        s.clear().unwrap();
        assert!(!s.contains("x") && !Seen::load(&p).contains("x"));
        assert!(s.clear().is_ok());
    }
}
