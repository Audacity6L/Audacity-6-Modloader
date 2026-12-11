use std::ffi::{CString, c_char};
use std::path::PathBuf;
use std::sync::OnceLock;

use audacity6_modapi::abi::A6Api;

struct Ctx {
    api: *const A6Api,
    id: CString,
}

// SAFETY: the loader's A6Api table is immutable and outlives the mod.
unsafe impl Send for Ctx {}
unsafe impl Sync for Ctx {}

static CTX: OnceLock<Ctx> = OnceLock::new();

#[doc(hidden)]
pub fn set_api(api: *const A6Api, id: &str) {
    let id = CString::new(id.replace('\0', "")).unwrap_or_default();
    let _ = CTX.set(Ctx { api, id });
}

/// Logging through the mod loader (no-op outside a loader).
pub struct ModLog;

impl ModLog {
    pub fn info(msg: &str) {
        let Some(c) = CTX.get() else { return };
        let Ok(m) = CString::new(msg.replace('\0', " ")) else { return };
        // SAFETY: api was non-null at init and points to the loader's table.
        unsafe { ((*c.api).log)(c.id.as_ptr(), m.as_ptr()) };
    }
}

/// Registration and config access through the mod loader. All calls are
/// no-ops (false / None) before `mod_entry!` init has run.
///
/// Callbacks are plain `extern "C-unwind"` functions (non-capturing); they run
/// on the loader's script fiber and must not call `wait`.
pub struct ModApi;

impl ModApi {
    /// Calls `cb` when virtual key `vk` is pressed. False if refused.
    pub fn register_key(vk: u32, cb: extern "C-unwind" fn()) -> bool {
        let Some(c) = CTX.get() else { return false };
        // SAFETY: api points to the loader's table; id is NUL-terminated.
        unsafe { ((*c.api).register_key)(c.id.as_ptr(), vk, cb) != 0 }
    }

    /// Registers a named command. It has no trigger until the Phase 2
    /// menu/console. False if refused (e.g. duplicate name).
    pub fn register_command(name: &str, cb: extern "C-unwind" fn()) -> bool {
        let Some(c) = CTX.get() else { return false };
        let Ok(n) = CString::new(name) else { return false };
        // SAFETY: as above; n is NUL-terminated.
        unsafe { ((*c.api).register_command)(c.id.as_ptr(), n.as_ptr(), cb) != 0 }
    }

    /// Per-mod config file path (the file need not exist).
    pub fn config_path() -> Option<PathBuf> {
        let c = CTX.get()?;
        // SAFETY: buf has `cap` bytes; the loader writes only when it fits.
        read_path(|buf, cap| unsafe { ((*c.api).config_path)(c.id.as_ptr(), buf, cap) })
    }
}

// `f(buf, cap)` returns the needed byte length (without NUL), 0 on error.
fn read_path(f: impl Fn(*mut c_char, usize) -> usize) -> Option<PathBuf> {
    let mut buf = vec![0u8; 512];
    for _ in 0..2 {
        let need = f(buf.as_mut_ptr().cast(), buf.len());
        if need == 0 {
            return None;
        }
        if need < buf.len() {
            buf.truncate(need);
            return String::from_utf8(buf).ok().map(PathBuf::from);
        }
        buf = vec![0u8; need + 1];
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(path: &'static str) -> impl Fn(*mut c_char, usize) -> usize {
        move |buf, cap| {
            if path.len() < cap {
                // SAFETY: buf holds cap bytes.
                unsafe {
                    std::ptr::copy_nonoverlapping(path.as_ptr().cast(), buf, path.len());
                    *buf.add(path.len()) = 0;
                }
            }
            path.len()
        }
    }

    #[test]
    fn short_path_fits_first_call() {
        assert_eq!(read_path(fake("C:/m/a.toml")), Some(PathBuf::from("C:/m/a.toml")));
    }

    #[test]
    fn long_path_uses_needed_length() {
        let p: &'static str = Box::leak("x".repeat(1000).into_boxed_str());
        assert_eq!(read_path(fake(p)), Some(PathBuf::from(p)));
    }

    #[test]
    fn zero_is_none_and_pre_init_is_noop() {
        assert_eq!(read_path(|_, _| 0), None);
        extern "C-unwind" fn cb() {}
        assert!(!ModApi::register_key(0x41, cb));
        assert!(!ModApi::register_command("x", cb));
        assert_eq!(ModApi::config_path(), None);
    }
}
