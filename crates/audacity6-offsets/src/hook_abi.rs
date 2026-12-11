//! FFI bindings for all 22 exports of `AudacityHook.dll` / `ViceHook.dll` (`mods/SDK/inc/main.h`).
//!
//! Uses dynamic symbol resolution (`GetModuleHandleA` / `LoadLibraryA` + `GetProcAddress`)
//! on Windows so crates depending on `audacity6-offsets` compile cleanly for headless servers
//! as well as live in-game `.asi` plugins without requiring `AudacityHook.lib` at link time.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use audacity6_types::{Object, Ped, Vector3, Vehicle};
use thiserror::Error;

/// Block all keyboard input from reaching the game for the current frame.
pub const VH_BLOCK_KEYBOARD: u32 = 1;
/// Block gamepad D-pad, A, and B navigation from reaching the game for the current frame.
pub const VH_BLOCK_PAD_NAV: u32 = 2;

/// Entry point signature passed to `scriptRegister`.
pub type ScriptMainFn = extern "C" fn();

/// Keyboard/gamepad callback signature passed to `keyboardHandlerRegister`.
pub type KeyboardHandlerFn = extern "C" fn(
    key: u32,
    repeats: u16,
    scan_code: u8,
    is_extended: i32,
    is_with_alt: i32,
    was_down_before: i32,
    is_up_now: i32,
);

/// Errors returned while resolving or invoking `AudacityHook.dll` / `ViceHook.dll`.
#[derive(Debug, Error)]
pub enum HookError {
    #[error("AudacityHook.dll / ViceHook.dll is only available on Windows")]
    UnsupportedPlatform,
    #[error("neither AudacityHook.dll nor ViceHook.dll is loaded in this process")]
    LibraryNotLoaded,
    #[error("missing required hook export: {0}")]
    MissingExport(&'static str),
}

/// Function pointer table for all 22 exports of `AudacityHook.dll` / `ViceHook.dll`.
#[derive(Clone, Copy)]
pub struct HookExports {
    pub script_register: unsafe extern "C" fn(*mut c_void, ScriptMainFn),
    pub script_unregister: unsafe extern "C" fn(*mut c_void),
    pub script_wait: unsafe extern "C" fn(u32),
    pub native_init: unsafe extern "C" fn(u64),
    pub native_push64: unsafe extern "C" fn(u64),
    pub native_call: unsafe extern "C" fn() -> *mut u64,
    pub native_exists: unsafe extern "C" fn(u64) -> i32,
    pub keyboard_handler_register: unsafe extern "C" fn(KeyboardHandlerFn),
    pub keyboard_handler_unregister: unsafe extern "C" fn(KeyboardHandlerFn),
    pub block_game_input: unsafe extern "C" fn(u32),
    pub draw_rect: unsafe extern "C" fn(f32, f32, f32, f32, u32),
    pub draw_text: unsafe extern "C" fn(*const c_char, f32, f32, f32, u32, c_int),
    pub create_texture: unsafe extern "C" fn(*const c_char) -> c_int,
    pub draw_image: unsafe extern "C" fn(c_int, f32, f32, f32, f32, f32),
    pub show_notification: unsafe extern "C" fn(*const c_char),
    pub spawn_object: unsafe extern "C" fn(u64, Vector3, *mut Object) -> i32,
    pub spawn_vehicle: unsafe extern "C" fn(u64, Vector3, f32, *mut Vehicle) -> i32,
    pub spawn_ped: unsafe extern "C" fn(u64, Vector3, f32, *mut Ped) -> i32,
    pub get_game_version: unsafe extern "C" fn() -> u32,
    pub get_hook_version: unsafe extern "C" fn() -> u32,
    pub log_line: unsafe extern "C" fn(*const c_char),
    pub get_game_base: unsafe extern "C" fn() -> *mut c_void,
}

impl HookExports {
    /// Resolves all exports from an already-loaded `AudacityHook.dll` or `ViceHook.dll`.
    #[cfg(windows)]
    pub fn resolve_loaded() -> Result<Self, HookError> {
        let module = unsafe {
            let h = GetModuleHandleA(c"AudacityHook.dll".as_ptr());
            if !h.is_null() {
                h
            } else {
                GetModuleHandleA(c"ViceHook.dll".as_ptr())
            }
        };
        if module.is_null() {
            return Err(HookError::LibraryNotLoaded);
        }
        unsafe { Self::from_module(module) }
    }

    #[cfg(not(windows))]
    pub fn resolve_loaded() -> Result<Self, HookError> {
        Err(HookError::UnsupportedPlatform)
    }

    /// Resolves all exports from a specific `HMODULE` handle.
    ///
    /// # Safety
    /// `module` must be a valid `HMODULE` for `AudacityHook.dll` or `ViceHook.dll`.
    #[cfg(windows)]
    pub unsafe fn from_module(module: *mut c_void) -> Result<Self, HookError> {
        macro_rules! load_sym {
            ($name:expr, $lit:literal) => {{
                let ptr = unsafe { GetProcAddress(module, $name.as_ptr()) };
                if ptr.is_null() {
                    return Err(HookError::MissingExport($lit));
                }
                unsafe { std::mem::transmute_copy(&ptr) }
            }};
        }

        Ok(Self {
            script_register: load_sym!(c"scriptRegister", "scriptRegister"),
            script_unregister: load_sym!(c"scriptUnregister", "scriptUnregister"),
            script_wait: load_sym!(c"scriptWait", "scriptWait"),
            native_init: load_sym!(c"nativeInit", "nativeInit"),
            native_push64: load_sym!(c"nativePush64", "nativePush64"),
            native_call: load_sym!(c"nativeCall", "nativeCall"),
            native_exists: load_sym!(c"nativeExists", "nativeExists"),
            keyboard_handler_register: load_sym!(c"keyboardHandlerRegister", "keyboardHandlerRegister"),
            keyboard_handler_unregister: load_sym!(c"keyboardHandlerUnregister", "keyboardHandlerUnregister"),
            block_game_input: load_sym!(c"blockGameInput", "blockGameInput"),
            draw_rect: load_sym!(c"drawRect", "drawRect"),
            draw_text: load_sym!(c"drawText", "drawText"),
            create_texture: load_sym!(c"createTexture", "createTexture"),
            draw_image: load_sym!(c"drawImage", "drawImage"),
            show_notification: load_sym!(c"showNotification", "showNotification"),
            spawn_object: load_sym!(c"spawnObject", "spawnObject"),
            spawn_vehicle: load_sym!(c"spawnVehicle", "spawnVehicle"),
            spawn_ped: load_sym!(c"spawnPed", "spawnPed"),
            get_game_version: load_sym!(c"getGameVersion", "getGameVersion"),
            get_hook_version: load_sym!(c"getHookVersion", "getHookVersion"),
            log_line: load_sym!(c"logLine", "logLine"),
            get_game_base: load_sym!(c"getGameBase", "getGameBase"),
        })
    }

    /// Safe wrapper around `logLine`.
    pub fn log(&self, msg: &str) {
        if let Ok(cstr) = CString::new(msg) {
            unsafe { (self.log_line)(cstr.as_ptr()) };
        }
    }

    /// Safe wrapper around `showNotification`.
    pub fn notify(&self, msg: &str) {
        if let Ok(cstr) = CString::new(msg) {
            unsafe { (self.show_notification)(cstr.as_ptr()) };
        }
    }

    /// Safe wrapper around `drawText`.
    pub fn draw_text_utf8(&self, text: &str, x: f32, y: f32, size: f32, rgba: u32, align: i32) {
        if let Ok(cstr) = CString::new(text) {
            unsafe { (self.draw_text)(cstr.as_ptr(), x, y, size, rgba, align) };
        }
    }

    /// Safe wrapper around `getGameBase`.
    pub fn game_base(&self) -> usize {
        unsafe { (self.get_game_base)() as usize }
    }

    /// Safe wrapper around `getGameVersion`.
    pub fn game_version(&self) -> u32 {
        unsafe { (self.get_game_version)() }
    }

    /// Safe wrapper around `getHookVersion`.
    pub fn hook_version(&self) -> u32 {
        unsafe { (self.get_hook_version)() }
    }

    /// Helper to read a C string safely if needed by callers.
    pub unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> &'a str {
        if ptr.is_null() {
            ""
        } else {
            unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
        }
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleA(lpModuleName: *const c_char) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const c_char) -> *mut c_void;
}
