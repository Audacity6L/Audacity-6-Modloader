use std::ffi::{c_char, c_void};

pub const A6_ABI: u32 = 1;

pub const SYM_INIT: &str = "a6_mod_init";
pub const SYM_TICK: &str = "a6_mod_tick";
pub const SYM_STOP: &str = "a6_mod_stop";

#[repr(C)]
pub struct A6Api {
    pub abi: u32,
    pub size: u32,
    pub log: extern "C-unwind" fn(mod_id: *const c_char, msg: *const c_char),
    pub register_command: extern "C-unwind" fn(
        mod_id: *const c_char,
        name: *const c_char,
        cb: extern "C-unwind" fn(),
    ) -> i32,
    pub register_key:
        extern "C-unwind" fn(mod_id: *const c_char, vk: u32, cb: extern "C-unwind" fn()) -> i32,
    // Writes the config file path as UTF-8 (NUL-terminated); returns the needed byte length.
    pub config_path:
        extern "C-unwind" fn(mod_id: *const c_char, buf: *mut c_char, cap: usize) -> usize,
    pub spawn_thread: extern "C-unwind" fn(
        mod_id: *const c_char,
        f: extern "C-unwind" fn(*mut c_void),
        arg: *mut c_void,
    ) -> i32,
}

pub type ModInitFn = extern "C-unwind" fn(*const A6Api) -> i32;
pub type ModTickFn = extern "C-unwind" fn();
pub type ModStopFn = extern "C-unwind" fn();

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = assert!(A6_ABI == 1);
    const _: () = assert!(size_of::<A6Api>() == 2 * 4 + 5 * size_of::<usize>());

    #[test]
    fn abi_is_stable() {
        assert_eq!(A6_ABI, 1);
        assert_eq!(size_of::<A6Api>(), 8 + 5 * size_of::<usize>());
    }

    #[test]
    fn symbol_names_are_nul_free() {
        for s in [SYM_INIT, SYM_TICK, SYM_STOP] {
            assert!(!s.is_empty() && !s.contains('\0'));
        }
        assert_eq!(SYM_INIT, "a6_mod_init");
    }
}
