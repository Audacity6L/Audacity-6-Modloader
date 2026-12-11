use std::ffi::{CStr, c_char, c_void};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use audacity6_modapi::abi::{A6_ABI, A6Api};
use audacity6_modapi::manifest::valid_id;

use crate::guard::guarded_call;
use crate::services::{Callback, Services};

pub const LOADER_ID: &str = "a6modloader";
pub const VK_INSERT: u32 = 0x2D;
pub const MAX_PENDING_KEYS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Ignore,
    Reload,
    Dispatch(u32),
}

pub fn classify_key(vk: u32, was_down_before: i32, is_up_now: i32) -> KeyAction {
    if was_down_before != 0 || is_up_now != 0 {
        KeyAction::Ignore
    } else if vk == VK_INSERT {
        KeyAction::Reload
    } else {
        KeyAction::Dispatch(vk)
    }
}

pub struct KeyQueue(Mutex<Vec<u32>>);

impl KeyQueue {
    pub const fn new() -> Self {
        KeyQueue(Mutex::new(Vec::new()))
    }

    pub fn push(&self, vk: u32) {
        let mut q = self.0.lock().unwrap_or_else(|p| p.into_inner());
        if q.len() < MAX_PENDING_KEYS {
            q.push(vk);
        }
    }

    pub fn take(&self) -> Vec<u32> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(|p| p.into_inner()))
    }
}

impl Default for KeyQueue {
    fn default() -> Self {
        Self::new()
    }
}

pub fn lock(m: &Mutex<Services>) -> MutexGuard<'_, Services> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

pub fn dispatch_key(svc: &Mutex<Services>, vk: u32) -> usize {
    // Clone under the lock, call without it: callbacks may re-enter the API.
    let cbs = lock(svc).key_callbacks(vk);
    let mut ok = 0;
    for (id, cb) in cbs {
        match guarded_call(|| cb()) {
            Ok(()) => ok += 1,
            Err(e) => lock(svc).log(&id, &format!("key 0x{vk:02X} failed: {e}")),
        }
    }
    ok
}

unsafe fn mod_id<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        return None;
    }
    // SAFETY: caller guarantees a NUL-terminated string.
    let id = unsafe { CStr::from_ptr(p) }.to_str().ok()?;
    valid_id(id).then_some(id)
}

pub(crate) unsafe fn log_impl(svc: &Mutex<Services>, id: *const c_char, msg: *const c_char) -> bool {
    // SAFETY: forwarded caller contract.
    let Some(id) = (unsafe { mod_id(id) }) else { return false };
    let msg = if msg.is_null() {
        std::borrow::Cow::Borrowed("")
    } else {
        // SAFETY: forwarded caller contract.
        unsafe { CStr::from_ptr(msg) }.to_string_lossy()
    };
    lock(svc).log(id, &msg);
    true
}

pub(crate) unsafe fn register_command_impl(
    svc: &Mutex<Services>,
    id: *const c_char,
    name: *const c_char,
    cb: Callback,
) -> i32 {
    // SAFETY: forwarded caller contract.
    let Some(id) = (unsafe { mod_id(id) }) else { return 0 };
    if name.is_null() {
        return 0;
    }
    // SAFETY: forwarded caller contract.
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else { return 0 };
    if name.is_empty() {
        return 0;
    }
    lock(svc).register_command(id, name, cb) as i32
}

pub(crate) unsafe fn register_key_impl(svc: &Mutex<Services>, id: *const c_char, vk: u32, cb: Callback) -> i32 {
    // SAFETY: forwarded caller contract.
    let Some(id) = (unsafe { mod_id(id) }) else { return 0 };
    lock(svc).register_key(id, vk, cb) as i32
}

pub(crate) unsafe fn config_path_impl(
    svc: &Mutex<Services>,
    id: *const c_char,
    buf: *mut c_char,
    cap: usize,
) -> usize {
    // SAFETY: forwarded caller contract.
    let Some(id) = (unsafe { mod_id(id) }) else { return 0 };
    let path = lock(svc).config_path(id);
    let Some(s) = path.to_str() else { return 0 };
    let bytes = s.as_bytes();
    if !buf.is_null() && bytes.len() < cap {
        // SAFETY: buf holds `cap` bytes and len + 1 <= cap.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr().cast::<c_char>(), buf, bytes.len());
            *buf.add(bytes.len()) = 0;
        }
    }
    bytes.len()
}

pub(crate) unsafe fn spawn_thread_impl(svc: &Mutex<Services>, id: *const c_char) -> i32 {
    // SAFETY: forwarded caller contract.
    if let Some(id) = unsafe { mod_id(id) } {
        lock(svc).log(id, "spawn_thread is not supported yet (phase 1); refused");
    }
    0
}

static SERVICES: OnceLock<Arc<Mutex<Services>>> = OnceLock::new();

pub fn install(s: Arc<Mutex<Services>>) -> bool {
    SERVICES.set(s).is_ok()
}

extern "C-unwind" fn shim_log(id: *const c_char, msg: *const c_char) {
    if let Some(s) = SERVICES.get() {
        // SAFETY: the mod passes NUL-terminated strings or null.
        unsafe { log_impl(s, id, msg) };
    }
}

extern "C-unwind" fn shim_register_command(id: *const c_char, name: *const c_char, cb: Callback) -> i32 {
    // SAFETY: the mod passes NUL-terminated strings or null.
    SERVICES.get().map_or(0, |s| unsafe { register_command_impl(s, id, name, cb) })
}

extern "C-unwind" fn shim_register_key(id: *const c_char, vk: u32, cb: Callback) -> i32 {
    // SAFETY: the mod passes a NUL-terminated string or null.
    SERVICES.get().map_or(0, |s| unsafe { register_key_impl(s, id, vk, cb) })
}

// Path is UTF-8; returns the needed byte length, writes only if it fits with the NUL.
extern "C-unwind" fn shim_config_path(id: *const c_char, buf: *mut c_char, cap: usize) -> usize {
    // SAFETY: the mod passes a NUL-terminated id and a buffer of `cap` bytes (or null).
    SERVICES.get().map_or(0, |s| unsafe { config_path_impl(s, id, buf, cap) })
}

extern "C-unwind" fn shim_spawn_thread(
    id: *const c_char,
    _f: extern "C-unwind" fn(*mut c_void),
    _arg: *mut c_void,
) -> i32 {
    // SAFETY: the mod passes a NUL-terminated string or null.
    SERVICES.get().map_or(0, |s| unsafe { spawn_thread_impl(s, id) })
}

pub static API: A6Api = A6Api {
    abi: A6_ABI,
    size: size_of::<A6Api>() as u32,
    log: shim_log,
    register_command: shim_register_command,
    register_key: shim_register_key,
    config_path: shim_config_path,
    spawn_thread: shim_spawn_thread,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("a6-api-{tag}-{}", std::process::id()))
    }

    fn svc(tag: &str) -> (Mutex<Services>, Arc<Mutex<Vec<String>>>) {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = lines.clone();
        let s = Services::new(root(tag), Box::new(move |l| sink.lock().unwrap().push(l.to_string())));
        (Mutex::new(s), lines)
    }

    fn c(s: &str) -> CString {
        CString::new(s).unwrap()
    }

    extern "C-unwind" fn nop() {}

    const BAD_IDS: [&[u8]; 6] = [b"../x", b"A", b"", b"a b", b"\xff\xfe", b"a/b"];

    #[test]
    fn invalid_ids_rejected_before_services() {
        let (s, lines) = svc("ids");
        let long = "a".repeat(49);
        let mut bad: Vec<CString> = BAD_IDS.iter().map(|b| CString::new(*b).unwrap()).collect();
        bad.push(c(&long));
        let mut buf = [0 as c_char; 260];
        for id in &bad {
            unsafe {
                assert_eq!(register_key_impl(&s, id.as_ptr(), 0x41, nop), 0);
                assert_eq!(register_command_impl(&s, id.as_ptr(), c("cmd").as_ptr(), nop), 0);
                assert!(!log_impl(&s, id.as_ptr(), c("m").as_ptr()));
                assert_eq!(config_path_impl(&s, id.as_ptr(), buf.as_mut_ptr(), buf.len()), 0);
            }
        }
        unsafe {
            assert_eq!(register_key_impl(&s, std::ptr::null(), 0x41, nop), 0);
            assert!(!log_impl(&s, std::ptr::null(), c("m").as_ptr()));
        }
        assert_eq!(dispatch_key(&s, 0x41), 0);
        assert!(!lock(&s).run_command("cmd"));
        assert!(lines.lock().unwrap().is_empty());
        assert!(!root("ids").exists());
    }

    #[test]
    fn valid_id_registers_and_logs() {
        let (s, lines) = svc("valid");
        let id = c("my_mod-1");
        unsafe {
            assert_eq!(register_key_impl(&s, id.as_ptr(), 0x42, nop), 1);
            assert_eq!(register_command_impl(&s, id.as_ptr(), c("go").as_ptr(), nop), 1);
            assert_eq!(register_command_impl(&s, id.as_ptr(), c("go").as_ptr(), nop), 0);
            assert!(log_impl(&s, id.as_ptr(), c("hello").as_ptr()));
        }
        assert_eq!(dispatch_key(&s, 0x42), 1);
        assert!(lock(&s).run_command("go"));
        assert_eq!(*lines.lock().unwrap(), vec!["[my_mod-1] hello".to_string()]);
    }

    #[test]
    fn config_path_writes_only_when_it_fits() {
        let (s, _) = svc("cfg");
        let id = c("m");
        let expect = root("cfg").join("m").join("config.toml");
        let want = expect.to_str().unwrap().as_bytes().to_vec();
        let mut small = [7 as c_char; 4];
        let n = unsafe { config_path_impl(&s, id.as_ptr(), small.as_mut_ptr(), small.len()) };
        assert_eq!(n, want.len());
        assert!(small.iter().all(|b| *b == 7));
        assert_eq!(unsafe { config_path_impl(&s, id.as_ptr(), std::ptr::null_mut(), 0) }, want.len());
        let mut buf = vec![7 as c_char; want.len() + 1];
        let n = unsafe { config_path_impl(&s, id.as_ptr(), buf.as_mut_ptr(), buf.len()) };
        assert_eq!(n, want.len());
        let got = unsafe { CStr::from_ptr(buf.as_ptr()) };
        assert_eq!(got.to_bytes(), &want[..]);
        let _ = std::fs::remove_dir_all(root("cfg"));
    }

    #[test]
    fn spawn_thread_refused_and_logged() {
        let (s, lines) = svc("spawn");
        assert_eq!(unsafe { spawn_thread_impl(&s, c("m").as_ptr()) }, 0);
        assert_eq!(lines.lock().unwrap().len(), 1);
        assert_eq!(unsafe { spawn_thread_impl(&s, c("..").as_ptr()) }, 0);
        assert_eq!(lines.lock().unwrap().len(), 1);
    }

    static REENTRANT: OnceLock<Mutex<Services>> = OnceLock::new();
    static REENTRANT_HITS: AtomicUsize = AtomicUsize::new(0);

    extern "C-unwind" fn reenter() {
        let s = REENTRANT.get().unwrap();
        REENTRANT_HITS.fetch_add(1, Ordering::SeqCst);
        let id = c("r");
        unsafe {
            register_key_impl(s, id.as_ptr(), 0x44, nop);
            log_impl(s, id.as_ptr(), c("inside").as_ptr());
        }
        lock(s).release("other");
    }

    extern "C-unwind" fn boom() {
        panic!("kaputt");
    }

    #[test]
    fn dispatch_drops_lock_before_callbacks() {
        let s = REENTRANT.get_or_init(|| svc("reenter").0);
        let id = c("r");
        unsafe {
            assert_eq!(register_key_impl(s, id.as_ptr(), 0x43, boom), 1);
            assert_eq!(register_key_impl(s, id.as_ptr(), 0x43, reenter), 1);
        }
        assert_eq!(dispatch_key(s, 0x43), 1);
        assert_eq!(REENTRANT_HITS.load(Ordering::SeqCst), 1);
        assert_eq!(dispatch_key(s, 0x44), 1);
    }

    #[test]
    fn panicking_dispatch_logged_with_owner() {
        let (s, lines) = svc("boom");
        unsafe { register_key_impl(&s, c("bad").as_ptr(), 0x45, boom) };
        assert_eq!(dispatch_key(&s, 0x45), 0);
        let l = lines.lock().unwrap();
        assert_eq!(l.len(), 1);
        assert!(l[0].starts_with("[bad] ") && l[0].contains("kaputt"), "{}", l[0]);
    }

    #[test]
    fn insert_fresh_press_reloads_only() {
        assert_eq!(classify_key(VK_INSERT, 0, 0), KeyAction::Reload);
        assert_eq!(classify_key(VK_INSERT, 1, 0), KeyAction::Ignore);
        assert_eq!(classify_key(VK_INSERT, 1, 1), KeyAction::Ignore);
        assert_eq!(classify_key(0x75, 0, 0), KeyAction::Dispatch(0x75));
        assert_eq!(classify_key(0x75, 1, 0), KeyAction::Ignore);
        assert_eq!(classify_key(0x75, 0, 1), KeyAction::Ignore);
    }

    #[test]
    fn key_queue_is_capped_and_drains() {
        let q = KeyQueue::new();
        for vk in 0..(MAX_PENDING_KEYS as u32 + 10) {
            q.push(vk);
        }
        let got = q.take();
        assert_eq!(got.len(), MAX_PENDING_KEYS);
        assert_eq!(got[0], 0);
        assert!(q.take().is_empty());
    }

    #[test]
    fn api_table_header() {
        assert_eq!(API.abi, A6_ABI);
        assert_eq!(API.size as usize, size_of::<A6Api>());
    }
}
