use std::collections::HashMap;
use std::path::PathBuf;

use crate::guard::guarded;

pub type Callback = extern "C-unwind" fn();

pub struct Services {
    config_root: PathBuf,
    log: Box<dyn Fn(&str) + Send>,
    commands: HashMap<String, (String, Callback)>,
    keys: Vec<(String, u32, Callback)>,
}

impl Services {
    pub fn new(config_root: PathBuf, log: Box<dyn Fn(&str) + Send>) -> Self {
        Self { config_root, log, commands: HashMap::new(), keys: Vec::new() }
    }

    pub fn register_command(&mut self, mod_id: &str, name: &str, cb: Callback) -> bool {
        if self.commands.contains_key(name) {
            return false;
        }
        self.commands.insert(name.to_string(), (mod_id.to_string(), cb));
        true
    }

    pub fn register_key(&mut self, mod_id: &str, vk: u32, cb: Callback) -> bool {
        self.keys.push((mod_id.to_string(), vk, cb));
        true
    }

    fn call(&self, owner: &str, what: &str, cb: Callback) -> bool {
        match guarded(|| cb()) {
            Ok(()) => true,
            Err(e) => {
                self.log(owner, &format!("{what} failed: {e}"));
                false
            }
        }
    }

    pub fn on_key(&self, vk: u32) -> usize {
        self.keys
            .iter()
            .filter(|(_, k, _)| *k == vk)
            .filter(|(id, _, cb)| self.call(id, &format!("key 0x{vk:02X}"), *cb))
            .count()
    }

    pub fn key_callbacks(&self, vk: u32) -> Vec<(String, Callback)> {
        self.keys
            .iter()
            .filter(|(_, k, _)| *k == vk)
            .map(|(id, _, cb)| (id.clone(), *cb))
            .collect()
    }

    pub fn run_command(&self, name: &str) -> bool {
        match self.commands.get(name) {
            Some((id, cb)) => self.call(id, &format!("command {name}"), *cb),
            None => false,
        }
    }

    pub fn release(&mut self, mod_id: &str) {
        self.commands.retain(|_, (id, _)| id != mod_id);
        self.keys.retain(|(id, _, _)| id != mod_id);
    }

    pub fn config_path(&self, mod_id: &str) -> PathBuf {
        let dir = self.config_root.join(mod_id);
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.log(mod_id, &format!("config dir failed: {e}"));
        }
        dir.join("config.toml")
    }

    pub fn log(&self, mod_id: &str, msg: &str) {
        (self.log)(&format!("[{mod_id}] {msg}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    static PANIC_HITS: AtomicUsize = AtomicUsize::new(0);
    static RELEASE_HITS: AtomicUsize = AtomicUsize::new(0);

    extern "C-unwind" fn hit() {}

    extern "C-unwind" fn panic_test_hit() {
        PANIC_HITS.fetch_add(1, Ordering::SeqCst);
    }

    extern "C-unwind" fn release_test_hit() {
        RELEASE_HITS.fetch_add(1, Ordering::SeqCst);
    }

    extern "C-unwind" fn boom() {
        panic!("boom");
    }

    fn temp_root(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("a6-services-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        p
    }

    fn cleanup(tag: &str) {
        let _ = std::fs::remove_dir_all(temp_root(tag));
    }

    fn svc(tag: &str) -> Services {
        Services::new(temp_root(tag), Box::new(|_| {}))
    }

    #[test]
    fn release_removes_commands_and_keys() {
        let mut s = svc("release");
        assert!(s.register_command("a", "cmd", hit));
        assert!(s.register_key("a", 0x41, release_test_hit));
        assert!(s.register_command("b", "other", hit));
        assert!(s.register_key("b", 0x41, release_test_hit));
        s.release("a");
        assert!(!s.run_command("cmd"));
        assert_eq!(s.on_key(0x41), 1);
        assert_eq!(RELEASE_HITS.load(Ordering::SeqCst), 1);
        assert!(s.run_command("other"));
        assert!(s.register_command("c", "cmd", hit));
        cleanup("release");
    }

    #[test]
    fn key_callbacks_lists_matching_in_order() {
        let mut s = svc("keycbs");
        s.register_key("a", 0x41, hit);
        s.register_key("b", 0x42, hit);
        s.register_key("c", 0x41, boom);
        let got: Vec<String> = s.key_callbacks(0x41).into_iter().map(|(id, _)| id).collect();
        assert_eq!(got, ["a", "c"]);
        assert!(s.key_callbacks(0x99).is_empty());
        s.release("a");
        assert_eq!(s.key_callbacks(0x41).len(), 1);
    }

    #[test]
    fn duplicate_command_rejected() {
        let mut s = svc("dup");
        assert!(s.register_command("a", "cmd", hit));
        assert!(!s.register_command("b", "cmd", hit));
    }

    #[test]
    fn panicking_key_callback_is_contained() {
        let mut s = svc("panic");
        assert!(s.register_key("a", 0x42, boom));
        assert!(s.register_key("b", 0x42, panic_test_hit));
        assert_eq!(s.on_key(0x42), 1);
        assert_eq!(PANIC_HITS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn config_path_does_not_touch_existing_file() {
        let s = svc("config");
        let p = s.config_path("m");
        assert!(p.parent().unwrap().is_dir());
        assert!(!p.exists());
        std::fs::write(&p, b"not = [valid toml").unwrap();
        let p2 = s.config_path("m");
        assert_eq!(p, p2);
        assert_eq!(std::fs::read(&p2).unwrap(), b"not = [valid toml");
        assert_eq!(p.file_name().unwrap(), "config.toml");
        cleanup("config");
    }

    #[test]
    fn log_has_mod_prefix() {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = lines.clone();
        let s = Services::new(
            temp_root("log"),
            Box::new(move |l| sink.lock().unwrap().push(l.to_string())),
        );
        s.log("mymod", "hello");
        assert_eq!(*lines.lock().unwrap(), vec!["[mymod] hello".to_string()]);
        cleanup("log");
    }
}
