use audacity6_modapi::discover::Found;
use audacity6_modapi::manifest::ReloadPolicy;
use audacity6_modapi::version::{ApiVersion, is_compatible};

pub trait ModBackend {
    fn load(&mut self, found: &Found) -> Result<LoadedMod, String>;
    fn init(&mut self, m: &LoadedMod) -> Result<(), String>;
    fn tick(&mut self, m: &LoadedMod) -> Result<(), String>;
    fn stop(&mut self, m: &LoadedMod) -> Result<(), String>;
    fn unload(&mut self, m: LoadedMod);
    // Drop the mod's registered commands/keys without unloading it.
    fn release(&mut self, m: &LoadedMod);
    fn log(&self, _msg: &str) {}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedMod {
    pub id: String,
    pub handle: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Running,
    Failed(String),
    Rejected(String),
    Stopped,
    NeedsRestart,
}

struct Entry {
    found: Found,
    state: State,
    loaded: Option<LoadedMod>,
}

pub struct Host<B: ModBackend> {
    backend: B,
    loader_api: ApiVersion,
    entries: Vec<Entry>,
}

impl<B: ModBackend> Host<B> {
    pub fn new(backend: B, loader_api: ApiVersion) -> Self {
        Host { backend, loader_api, entries: Vec::new() }
    }

    pub fn add(&mut self, f: Found) {
        let id = f.manifest.id.clone();
        if let Some(i) = self.entries.iter().position(|e| e.found.manifest.id == id) {
            self.stop_and_unload(i);
            self.entries[i].found = f;
            self.start(i);
            return;
        }
        self.entries.push(Entry { found: f, state: State::Stopped, loaded: None });
        let i = self.entries.len() - 1;
        self.start(i);
    }

    pub fn tick_all(&mut self) {
        for e in &mut self.entries {
            if e.state != State::Running {
                continue;
            }
            let Some(m) = &e.loaded else { continue };
            if let Err(msg) = self.backend.tick(m) {
                self.backend.release(m);
                e.state = State::Failed(msg);
            }
        }
    }

    pub fn reload(&mut self, id: &str) {
        let Some(i) = self.entries.iter().position(|e| e.found.manifest.id == id) else {
            return;
        };
        let e = &self.entries[i];
        if e.loaded.is_some() && e.found.manifest.reload == ReloadPolicy::Restart {
            self.entries[i].state = State::NeedsRestart;
            return;
        }
        self.stop_and_unload(i);
        self.start(i);
    }

    pub fn reload_all(&mut self) {
        let ids: Vec<String> = self.entries.iter().map(|e| e.found.manifest.id.clone()).collect();
        for id in ids {
            self.reload(&id);
        }
    }

    pub fn state(&self, id: &str) -> Option<&State> {
        self.entries.iter().find(|e| e.found.manifest.id == id).map(|e| &e.state)
    }

    fn stop_and_unload(&mut self, i: usize) {
        if let Some(m) = self.entries[i].loaded.take() {
            self.stop_guarded(&m);
            self.backend.unload(m);
        }
    }

    // Failed mods stay loaded and may hold detours: stop must run before unload.
    fn stop_guarded(&mut self, m: &LoadedMod) {
        if let Err(e) = self.backend.stop(m) {
            self.backend.log(&format!("stop of {} failed: {e}", m.id));
        }
    }

    fn start(&mut self, i: usize) {
        let e = &mut self.entries[i];
        if !is_compatible(self.loader_api, e.found.manifest.api) {
            e.state = State::Rejected(format!(
                "api {}.{} not supported by loader {}.{}",
                e.found.manifest.api.major,
                e.found.manifest.api.minor,
                self.loader_api.major,
                self.loader_api.minor
            ));
            return;
        }
        let m = match self.backend.load(&e.found) {
            Ok(m) => m,
            Err(msg) => {
                e.state = State::Failed(msg);
                return;
            }
        };
        match self.backend.init(&m) {
            Ok(()) => {
                e.loaded = Some(m);
                e.state = State::Running;
            }
            Err(msg) => {
                if let Err(se) = self.backend.stop(&m) {
                    self.backend.log(&format!("stop of {} failed: {se}", m.id));
                }
                self.backend.unload(m);
                e.state = State::Failed(msg);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use audacity6_modapi::manifest::{Manifest, ModKind};
    use std::cell::RefCell;
    use std::collections::HashSet;
    use std::path::PathBuf;
    use std::rc::Rc;

    #[derive(Default)]
    struct Shared {
        log: Vec<String>,
        fail: HashSet<String>,
    }

    struct MockBackend(Rc<RefCell<Shared>>);

    impl MockBackend {
        fn step(&self, op: &str, id: &str) -> Result<(), String> {
            let mut s = self.0.borrow_mut();
            s.log.push(format!("{op}:{id}"));
            if s.fail.contains(&format!("{op}:{id}")) {
                Err(format!("{op} boom"))
            } else {
                Ok(())
            }
        }
    }

    impl ModBackend for MockBackend {
        fn load(&mut self, f: &Found) -> Result<LoadedMod, String> {
            self.step("load", &f.manifest.id)?;
            Ok(LoadedMod { id: f.manifest.id.clone(), handle: 1 })
        }
        fn init(&mut self, m: &LoadedMod) -> Result<(), String> {
            self.step("init", &m.id)
        }
        fn tick(&mut self, m: &LoadedMod) -> Result<(), String> {
            self.step("tick", &m.id)
        }
        fn stop(&mut self, m: &LoadedMod) -> Result<(), String> {
            self.step("stop", &m.id)
        }
        fn unload(&mut self, m: LoadedMod) {
            let _ = self.step("unload", &m.id);
        }
        fn release(&mut self, m: &LoadedMod) {
            let _ = self.step("release", &m.id);
        }
    }

    fn found(id: &str, minor: u16, reload: ReloadPolicy) -> Found {
        Found {
            dir: PathBuf::from(id),
            manifest: Manifest {
                id: id.into(),
                name: id.into(),
                version: "1.0.0".into(),
                api: ApiVersion { major: 1, minor },
                kind: ModKind::Native,
                entry: format!("{id}.dll"),
                reload,
                description: None,
            },
        }
    }

    fn host() -> (Host<MockBackend>, Rc<RefCell<Shared>>) {
        let sh = Rc::new(RefCell::new(Shared::default()));
        let h = Host::new(MockBackend(sh.clone()), ApiVersion { major: 1, minor: 0 });
        (h, sh)
    }

    fn count(sh: &Rc<RefCell<Shared>>, entry: &str) -> usize {
        sh.borrow().log.iter().filter(|l| *l == entry).count()
    }

    #[test]
    fn too_high_minor_rejected_without_load() {
        let (mut h, sh) = host();
        h.add(found("a", 5, ReloadPolicy::Live));
        assert!(matches!(h.state("a"), Some(State::Rejected(_))));
        assert_eq!(count(&sh, "load:a"), 0);
    }

    #[test]
    fn tick_all_ticks_running_mods() {
        let (mut h, sh) = host();
        h.add(found("a", 0, ReloadPolicy::Live));
        h.add(found("b", 0, ReloadPolicy::Live));
        h.tick_all();
        assert_eq!(h.state("a"), Some(&State::Running));
        assert_eq!(count(&sh, "tick:a"), 1);
        assert_eq!(count(&sh, "tick:b"), 1);
    }

    #[test]
    fn tick_error_fails_only_that_mod() {
        let (mut h, sh) = host();
        sh.borrow_mut().fail.insert("tick:a".into());
        h.add(found("a", 0, ReloadPolicy::Live));
        h.add(found("b", 0, ReloadPolicy::Live));
        h.tick_all();
        h.tick_all();
        assert!(matches!(h.state("a"), Some(State::Failed(_))));
        assert_eq!(h.state("b"), Some(&State::Running));
        assert_eq!(count(&sh, "tick:a"), 1);
        assert_eq!(count(&sh, "tick:b"), 2);
        assert_eq!(count(&sh, "release:a"), 1);
        assert_eq!(count(&sh, "release:b"), 0);
    }

    #[test]
    fn init_error_fails_and_unloads() {
        let (mut h, sh) = host();
        sh.borrow_mut().fail.insert("init:a".into());
        h.add(found("a", 0, ReloadPolicy::Live));
        assert!(matches!(h.state("a"), Some(State::Failed(_))));
        assert_eq!(count(&sh, "unload:a"), 1);
        assert_eq!(sh.borrow().log[1..], ["init:a", "stop:a", "unload:a"]);
    }

    #[test]
    fn tick_failed_mod_is_stopped_before_unload_on_reload() {
        let (mut h, sh) = host();
        sh.borrow_mut().fail.insert("tick:a".into());
        h.add(found("a", 0, ReloadPolicy::Live));
        h.tick_all();
        sh.borrow_mut().fail.clear();
        sh.borrow_mut().log.clear();
        h.reload("a");
        assert_eq!(sh.borrow().log, ["stop:a", "unload:a", "load:a", "init:a"]);
    }

    #[test]
    fn stop_error_on_reload_still_unloads_and_restarts() {
        let (mut h, sh) = host();
        h.add(found("a", 0, ReloadPolicy::Live));
        sh.borrow_mut().fail.insert("stop:a".into());
        h.reload("a");
        assert_eq!(
            sh.borrow().log[2..],
            ["stop:a", "unload:a", "load:a", "init:a"]
        );
        assert_eq!(h.state("a"), Some(&State::Running));
    }

    #[test]
    fn add_existing_id_replaces_in_place_without_leak() {
        let (mut h, sh) = host();
        h.add(found("a", 0, ReloadPolicy::Live));
        h.add(found("b", 0, ReloadPolicy::Live));
        sh.borrow_mut().log.clear();
        h.add(found("a", 0, ReloadPolicy::Live));
        assert_eq!(sh.borrow().log, ["stop:a", "unload:a", "load:a", "init:a"]);
        sh.borrow_mut().log.clear();
        h.tick_all();
        assert_eq!(sh.borrow().log, ["tick:a", "tick:b"]);
    }

    #[test]
    fn restart_mod_needs_restart_and_stays_loaded() {
        let (mut h, sh) = host();
        h.add(found("a", 0, ReloadPolicy::Restart));
        h.reload("a");
        assert_eq!(h.state("a"), Some(&State::NeedsRestart));
        assert_eq!(count(&sh, "unload:a"), 0);
        assert_eq!(count(&sh, "stop:a"), 0);
        h.tick_all();
        assert_eq!(count(&sh, "tick:a"), 0);
    }

    #[test]
    fn load_error_fails_without_panic() {
        let (mut h, sh) = host();
        sh.borrow_mut().fail.insert("load:a".into());
        h.add(found("a", 0, ReloadPolicy::Live));
        assert!(matches!(h.state("a"), Some(State::Failed(_))));
        h.tick_all();
        assert_eq!(count(&sh, "tick:a"), 0);
    }

    #[test]
    fn reload_unknown_id_is_noop() {
        let (mut h, sh) = host();
        h.reload("nope");
        assert!(sh.borrow().log.is_empty());
        assert_eq!(h.state("nope"), None);
    }

    #[test]
    fn reload_all_recovers_failed_mod() {
        let (mut h, sh) = host();
        sh.borrow_mut().fail.insert("tick:a".into());
        h.add(found("a", 0, ReloadPolicy::Live));
        h.tick_all();
        sh.borrow_mut().fail.clear();
        h.reload_all();
        assert_eq!(h.state("a"), Some(&State::Running));
        assert_eq!(count(&sh, "unload:a"), 1);
    }
}
