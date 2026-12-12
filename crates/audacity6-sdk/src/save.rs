//! Per-mod save data: a JSON key/value file next to the mod's config (`save.json`).
//!
//! Loaded once, kept in memory, written atomically (temp file, then rename) on [`Store::save`].

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::modentry::ModApi;

/// Key/value save file of one mod.
#[derive(Debug, Default)]
pub struct Store {
    path: Option<PathBuf>,
    data: BTreeMap<String, Value>,
    dirty: bool,
}

impl Store {
    /// Opens `save.json` in the folder of this mod's config file (see [`ModApi::config_path`]).
    /// Without a loader (tests, headless) the store lives in memory only.
    pub fn open() -> Store {
        let path = ModApi::config_path().map(|c| c.with_file_name("save.json"));
        match path {
            Some(p) => Store::open_at(p),
            None => Store::default(),
        }
    }

    /// Opens a save file at an explicit path. A missing or unreadable file starts empty.
    pub fn open_at(path: impl Into<PathBuf>) -> Store {
        let path = path.into();
        let data = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<BTreeMap<String, Value>>(&s).ok())
            .unwrap_or_default();
        Store {
            path: Some(path),
            data,
            dirty: false,
        }
    }

    /// The value under `key`, if present and of type `T`.
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        self.data
            .get(key)
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
    }

    /// The value under `key`, or `default` when missing or of another type.
    pub fn get_or<T: DeserializeOwned>(&self, key: &str, default: T) -> T {
        self.get(key).unwrap_or(default)
    }

    /// Sets `key` (kept in memory until [`Store::save`]). Values that cannot be serialized are ignored.
    pub fn set<T: Serialize>(&mut self, key: &str, value: T) {
        if let Ok(v) = serde_json::to_value(value)
            && self.data.get(key) != Some(&v)
        {
            self.data.insert(key.to_owned(), v);
            self.dirty = true;
        }
    }

    /// Removes `key`.
    pub fn remove(&mut self, key: &str) {
        self.dirty |= self.data.remove(key).is_some();
    }

    /// Whether `key` is present.
    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    /// Unsaved changes?
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Writes the file if anything changed. In-memory stores always succeed.
    pub fn save(&mut self) -> io::Result<()> {
        if !self.dirty {
            return Ok(());
        }
        if let Some(path) = &self.path {
            write_atomic(path, &serde_json::to_string_pretty(&self.data)?)?;
        }
        self.dirty = false;
        Ok(())
    }
}

fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_survive_a_save_and_reopen() {
        let dir = std::env::temp_dir().join(format!("a6sdk_save_{}", std::process::id()));
        let path = dir.join("save.json");
        let mut s = Store::open_at(&path);
        assert_eq!(s.get_or("arrests", 0u32), 0);
        s.set("arrests", 3u32);
        s.set("name", "Officer");
        assert!(s.is_dirty());
        s.save().unwrap();
        assert!(!s.is_dirty());
        let s = Store::open_at(&path);
        assert_eq!(s.get::<u32>("arrests"), Some(3));
        assert_eq!(s.get::<String>("name").as_deref(), Some("Officer"));
        assert_eq!(s.get::<u32>("name"), None);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn same_value_is_not_a_change() {
        let mut s = Store::default();
        s.set("k", 1);
        s.save().unwrap();
        s.set("k", 1);
        assert!(!s.is_dirty());
        s.remove("k");
        assert!(s.is_dirty() && !s.contains("k"));
    }
}
