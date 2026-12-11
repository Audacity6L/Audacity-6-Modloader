use std::path::PathBuf;
use std::process::Command;

use audacity6_modapi::abi::{SYM_INIT, SYM_STOP, SYM_TICK};

#[test]
#[cfg(windows)]
fn exports_contain_a6_symbols() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let st = Command::new(cargo)
        .args(["build", "-p", "hello_mod"])
        .current_dir(&root)
        .status()
        .unwrap();
    assert!(st.success());
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let dll = std::fs::read(target.join("debug").join("hello_mod.dll")).unwrap();
    // Export names are stored as NUL-terminated ASCII in the export directory.
    for sym in [SYM_INIT, SYM_TICK, SYM_STOP] {
        let mut needle = sym.as_bytes().to_vec();
        needle.push(0);
        assert!(
            dll.windows(needle.len()).any(|w| w == needle.as_slice()),
            "missing export {sym}"
        );
    }
}

#[test]
fn hello_mod_manifest_parses() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello_mod/mod.toml");
    let m = audacity6_modapi::manifest::parse(&std::fs::read_to_string(p).unwrap()).unwrap();
    assert_eq!(m.id, "hello_mod");
    assert_eq!(m.entry, "hello_mod.dll");
}
