use std::path::{Component, Path, PathBuf};

pub fn temp_copy_path_in(base: &Path, id: &str, pid: u32, n: u32) -> PathBuf {
    base.join("a6mods").join(format!("{id}-{pid}-{n}.dll"))
}

pub fn pick_copy_path(base: &Path, id: &str, pid: u32, next: &mut u32) -> Option<PathBuf> {
    // A slot whose file cannot be removed is still mapped (older loader instance
    // or a mod that pinned itself); skip it instead of failing.
    for _ in 0..1024 {
        let p = temp_copy_path_in(base, id, pid, *next);
        *next = next.wrapping_add(1);
        match std::fs::remove_file(&p) {
            Ok(()) => return Some(p),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(p),
            Err(_) => {}
        }
    }
    None
}

// Leftovers of earlier game runs; locked (still mapped) files fail to delete and stay.
pub fn clean_stale(base: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(base.join("a6mods")) else { return 0 };
    rd.flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dll")) && p.is_file())
        .filter(|p| std::fs::remove_file(p).is_ok())
        .count()
}

pub fn temp_copy_path(id: &str, pid: u32, n: u32) -> PathBuf {
    temp_copy_path_in(&std::env::temp_dir(), id, pid, n)
}

// The loader ships as `mods/a6modloader.dll` and is never copied by the hook. If it
// still runs from a temp copy, anchor on `<exe dir>/mods` instead.
pub fn loader_base(loader_dll: &Path, temp: &Path, exe_dir: &Path) -> (PathBuf, Option<String>) {
    let dir = loader_dll.parent().unwrap_or(Path::new(""));
    if dir.starts_with(temp) {
        let warn = format!(
            "loader runs from temp dir {}; using {} as base",
            dir.display(),
            exe_dir.join("mods").display()
        );
        return (exe_dir.join("mods"), Some(warn));
    }
    (dir.to_path_buf(), None)
}

pub fn mods_root(base: &Path) -> PathBuf {
    base.join("a6")
}

pub fn config_root(base: &Path) -> PathBuf {
    base.join("a6config")
}

pub fn resolve_entry(dir: &Path, entry: &str) -> Result<PathBuf, String> {
    let bad = |why: &str| Err(format!("entry {entry:?} rejected: {why}"));
    if entry.is_empty() {
        return bad("empty");
    }
    // Backslash and `:` are checked by hand so the rules hold on every host OS.
    if entry.contains(':') || entry.starts_with(['/', '\\']) {
        return bad("absolute or drive path");
    }
    if entry.split(['/', '\\']).any(|c| c == "..") {
        return bad("`..` not allowed");
    }
    let p = Path::new(entry);
    if p.is_absolute() || p.has_root() {
        return bad("absolute path");
    }
    let mut full = dir.to_path_buf();
    for c in p.components() {
        match c {
            Component::Normal(n) => full.push(n),
            Component::CurDir => {}
            _ => return bad("must stay inside the mod folder"),
        }
    }
    if !full.is_file() {
        return Err(format!("entry {entry:?} not found in {}", dir.display()));
    }
    let inside = match (dir.canonicalize(), full.canonicalize()) {
        (Ok(d), Ok(f)) => f.starts_with(d),
        _ => false,
    };
    if !inside {
        return bad("resolves outside the mod folder");
    }
    Ok(full)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn pkg() -> tempfile::TempDir {
        tempfile::Builder::new().prefix("a6 mods äöü ").tempdir().unwrap()
    }

    #[test]
    fn win_backend_copy_path_with_spaces_and_umlauts() {
        let base = PathBuf::from("C:\\Users\\Jörg Müller\\AppData\\Local\\Temp");
        let p = temp_copy_path_in(&base, "my_mod-2", 4242, 7);
        assert_eq!(p, base.join("a6mods").join("my_mod-2-4242-7.dll"));
        assert!(temp_copy_path("x", 1, 0).starts_with(std::env::temp_dir().join("a6mods")));

        let t = pkg();
        let p = temp_copy_path_in(t.path(), "x", 9, 1);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, b"dll").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"dll");
    }

    #[test]
    fn pick_copy_path_skips_busy_slots_and_reuses_stale() {
        let t = pkg();
        let busy = temp_copy_path_in(t.path(), "m", 9, 0);
        fs::create_dir_all(&busy).unwrap();
        let stale = temp_copy_path_in(t.path(), "m", 9, 1);
        fs::write(&stale, b"old").unwrap();
        let mut next = 0;
        assert_eq!(pick_copy_path(t.path(), "m", 9, &mut next), Some(stale.clone()));
        assert!(!stale.exists());
        assert_eq!(next, 2);
        assert_eq!(pick_copy_path(t.path(), "m", 9, &mut next), Some(temp_copy_path_in(t.path(), "m", 9, 2)));
        assert_eq!(next, 3);
    }

    #[test]
    fn clean_stale_removes_only_dlls_in_a6mods() {
        let t = pkg();
        assert_eq!(clean_stale(t.path()), 0);
        let d = t.path().join("a6mods");
        fs::create_dir_all(d.join("sub.dll")).unwrap();
        fs::write(d.join("a-1-0.dll"), b"x").unwrap();
        fs::write(d.join("b-1-1.DLL"), b"x").unwrap();
        fs::write(d.join("keep.txt"), b"x").unwrap();
        assert_eq!(clean_stale(t.path()), 2);
        assert!(d.join("keep.txt").exists() && d.join("sub.dll").exists());
        assert!(!d.join("a-1-0.dll").exists());
    }

    #[test]
    fn mods_and_config_root_next_to_loader() {
        let dll = PathBuf::from("D:\\Games\\GTA VI ä\\mods\\a6modloader.dll");
        let temp = PathBuf::from("C:\\Users\\Jörg Müller\\AppData\\Local\\Temp");
        let exe = PathBuf::from("D:\\Games\\GTA VI ä");
        let (base, warn) = loader_base(&dll, &temp, &exe);
        assert_eq!(base, PathBuf::from("D:\\Games\\GTA VI ä\\mods"));
        assert!(warn.is_none());
        assert_eq!(mods_root(&base), base.join("a6"));
        assert_eq!(config_root(&base), base.join("a6config"));
    }

    #[test]
    fn loader_in_temp_falls_back_to_exe_mods() {
        let temp = PathBuf::from("C:\\Users\\Jörg Müller\\AppData\\Local\\Temp");
        let exe = PathBuf::from("D:\\Games\\GTA VI ä");
        let dll = temp.join("a6 ä").join("a6modloader.dll");
        let (base, warn) = loader_base(&dll, &temp, &exe);
        assert_eq!(base, exe.join("mods"));
        assert!(warn.unwrap().contains("temp"));
        assert_eq!(mods_root(&base), exe.join("mods").join("a6"));
        assert_eq!(config_root(&base), exe.join("mods").join("a6config"));
        let sib = PathBuf::from("C:\\Users\\Jörg Müller\\AppData\\Local\\Temporary\\x.dll");
        assert!(loader_base(&sib, &temp, &exe).1.is_none());
    }

    #[test]
    fn entry_inside_dir_resolves() {
        let t = pkg();
        fs::create_dir_all(t.path().join("bin")).unwrap();
        fs::write(t.path().join("m.dll"), b"x").unwrap();
        fs::write(t.path().join("bin").join("n.dll"), b"x").unwrap();
        assert_eq!(resolve_entry(t.path(), "m.dll").unwrap(), t.path().join("m.dll"));
        assert_eq!(resolve_entry(t.path(), "./m.dll").unwrap(), t.path().join("m.dll"));
        assert_eq!(resolve_entry(t.path(), "bin/n.dll").unwrap(), t.path().join("bin").join("n.dll"));
    }

    #[test]
    fn entry_traversal_and_absolute_rejected() {
        let t = pkg();
        let inner = t.path().join("mod");
        fs::create_dir_all(&inner).unwrap();
        fs::write(t.path().join("outside.dll"), b"x").unwrap();
        let abs = t.path().join("outside.dll");
        for bad in [
            "../outside.dll",
            "sub/../../outside.dll",
            "..\\outside.dll",
            abs.to_str().unwrap(),
            "\\outside.dll",
            "/outside.dll",
            "C:outside.dll",
            "",
        ] {
            assert!(resolve_entry(&inner, bad).is_err(), "{bad:?} accepted");
        }
    }

    #[test]
    fn entry_missing_or_directory_rejected() {
        let t = pkg();
        fs::create_dir_all(t.path().join("d.dll")).unwrap();
        let e = resolve_entry(t.path(), "nope.dll").unwrap_err();
        assert!(e.contains("nope.dll"), "{e}");
        assert!(resolve_entry(t.path(), "d.dll").is_err());
    }
}
