use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::manifest::{self, Manifest};

#[derive(Debug, Clone)]
pub struct Found {
    pub dir: PathBuf,
    pub manifest: Manifest,
}

#[derive(Debug, Clone)]
pub struct Skipped {
    pub dir: PathBuf,
    pub reason: String,
}

pub fn discover(mods_root: &Path) -> (Vec<Found>, Vec<Skipped>) {
    let mut found = Vec::new();
    let mut skipped = Vec::new();
    let Ok(rd) = fs::read_dir(mods_root) else {
        return (found, skipped);
    };
    let mut dirs: Vec<PathBuf> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    let mut seen = HashSet::new();
    for dir in dirs {
        let path = dir.join("mod.toml");
        if !path.is_file() {
            continue;
        }
        let parsed = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| manifest::parse(&t).map_err(|e| e.to_string()));
        match parsed {
            Ok(m) if seen.contains(&m.id) => skipped.push(Skipped {
                reason: format!("duplicate id {:?}", m.id),
                dir,
            }),
            Ok(m) => {
                seen.insert(m.id.clone());
                found.push(Found { dir, manifest: m });
            }
            Err(reason) => skipped.push(Skipped { dir, reason }),
        }
    }
    found.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    (found, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn manifest(id: &str) -> String {
        format!("id = \"{id}\"\nname = \"N\"\nversion = \"1\"\napi = \"1.0\"\nentry = \"x.dll\"\n")
    }

    fn root() -> tempfile::TempDir {
        tempfile::Builder::new().prefix("mods ä ").tempdir().unwrap()
    }

    fn put(root: &Path, dir: &str, text: &str) {
        let d = root.join(dir);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("mod.toml"), text).unwrap();
    }

    #[test]
    fn finds_and_sorts_by_id() {
        let t = root();
        put(t.path(), "d1", &manifest("zeta"));
        put(t.path(), "d2", &manifest("alpha"));
        let (found, skipped) = discover(t.path());
        assert!(skipped.is_empty());
        let ids: Vec<_> = found.iter().map(|f| f.manifest.id.as_str()).collect();
        assert_eq!(ids, ["alpha", "zeta"]);
        assert_eq!(found[0].dir, t.path().join("d2"));
    }

    #[test]
    fn folder_without_manifest_ignored() {
        let t = root();
        fs::create_dir_all(t.path().join("empty")).unwrap();
        fs::write(t.path().join("file.txt"), "x").unwrap();
        put(t.path(), "ok", &manifest("ok"));
        let (found, skipped) = discover(t.path());
        assert_eq!(found.len(), 1);
        assert!(skipped.is_empty());
    }

    #[test]
    fn broken_manifest_skipped_rest_loaded() {
        let t = root();
        put(t.path(), "bad", "id = = [");
        put(t.path(), "ok", &manifest("ok"));
        let (found, skipped) = discover(t.path());
        assert_eq!(found.len(), 1);
        assert_eq!(skipped.len(), 1);
        assert_eq!(skipped[0].dir, t.path().join("bad"));
        assert!(!skipped[0].reason.is_empty());
    }

    #[test]
    fn duplicate_id_second_skipped() {
        let t = root();
        put(t.path(), "a", &manifest("same"));
        put(t.path(), "b", &manifest("same"));
        let (found, skipped) = discover(t.path());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].dir, t.path().join("a"));
        assert_eq!(skipped.len(), 1);
        assert_eq!(skipped[0].dir, t.path().join("b"));
        assert!(skipped[0].reason.contains("same"));
    }

    #[test]
    fn missing_root_is_empty() {
        let t = root();
        let (found, skipped) = discover(&t.path().join("nope"));
        assert!(found.is_empty() && skipped.is_empty());
    }
}
