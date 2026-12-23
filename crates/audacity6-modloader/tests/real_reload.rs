// The loader's backend with a real mod DLL: loads and unloads it many times.
#![cfg(windows)]
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

use audacity6_modapi::discover::Found;
use audacity6_modapi::version::LOADER_API;
use audacity6_modloader::lifecycle::{Host, State};
use audacity6_modloader::services::Services;
use audacity6_modloader::win_backend::WinBackend;

#[test]
fn a_real_mod_survives_many_reloads() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    assert!(Command::new(cargo).args(["build", "-p", "hello_mod"]).current_dir(&root).status().unwrap().success());
    let target = std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| root.join("target"));
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(target.join("debug/hello_mod.dll"), dir.path().join("hello_mod.dll")).unwrap();
    let manifest = std::fs::read_to_string(root.join("examples/hello_mod/mod.toml")).unwrap();
    let manifest = audacity6_modapi::manifest::parse(&manifest).unwrap();
    let lines = Arc::new(Mutex::new(Vec::new()));
    let sink = lines.clone();
    let log = Box::new(move |l: &str| sink.lock().unwrap().push(l.to_string()));
    let services = Arc::new(Mutex::new(Services::new(dir.path().join("config"), log)));
    let mut host = Host::new(WinBackend::new(services), LOADER_API);
    host.add(Found { dir: dir.path().to_path_buf(), manifest });
    for _ in 0..50 {
        host.tick_all();
        host.reload_all();
        // Without the hook the mod refuses to start: it says so and nothing breaks.
        assert!(matches!(host.state("hello_mod"), Some(State::Failed(e)) if e.contains("returned 2")), "{:?}", host.state("hello_mod"));
    }
    assert!(!lines.lock().unwrap().iter().any(|l| l.contains("faulted")));
}
