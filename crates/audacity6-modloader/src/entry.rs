use std::ffi::{OsString, c_void};
use std::os::windows::ffi::OsStringExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use audacity6_modapi::discover::discover;
use audacity6_modapi::version::LOADER_API;
use audacity6_offsets::HookExports;
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN, GetModuleFileNameW,
    GetModuleHandleExW,
};
use windows_sys::Win32::System::Diagnostics::Debug::OutputDebugStringA;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_INSERT};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::api::{self, KeyAction, KeyQueue, LOADER_ID, classify_key, dispatch_key};
use crate::gamelock;
use crate::paths::{config_root, loader_base, mods_root};
use crate::services::Services;
use crate::win_backend::WinBackend;
use crate::lifecycle::{Host, State};

static HOOK: OnceLock<HookExports> = OnceLock::new();
static RELOAD: AtomicBool = AtomicBool::new(false);
static KEYS: KeyQueue = KeyQueue::new();
const RELOAD_PAUSE: Duration = Duration::from_millis(500);

// Shipped as mods/a6modloader.dll (not .asi), so the hook never copies or reloads it.
// No DLL_PROCESS_DETACH path: the module is pinned.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(module: *mut c_void, reason: u32, _reserved: *mut c_void) -> i32 {
    const DLL_PROCESS_ATTACH: u32 = 1;
    if reason != DLL_PROCESS_ATTACH {
        return 1;
    }
    match HookExports::resolve_loaded() {
        Ok(hook) => {
            if HOOK.set(hook).is_ok() {
                // SAFETY: module is this DLL; the hook copies the function pointer.
                unsafe { (hook.script_register)(module, a6_loader_main) };
            }
        }
        Err(_) => report_no_hook(module as HMODULE),
    }
    1
}

// Silent failure would look like "mods do nothing": say why, in the debugger and
// in a6modloader.log next to the loader DLL.
fn report_no_hook(module: HMODULE) {
    let msg = format!(
        "[{LOADER_ID}] hook not loaded: AudacityHook.dll/ViceHook.dll must be loaded before a6modloader.dll; mods are not started"
    );
    let mut line = msg.clone().into_bytes();
    line.push(0);
    // SAFETY: line is NUL-terminated.
    unsafe { OutputDebugStringA(line.as_ptr()) };
    if let Some(dll) = module_file_name(module) {
        let log = dll.with_file_name("a6modloader.log");
        let _ = std::fs::write(log, format!("{msg}
"));
    }
}

fn module_file_name(h: HMODULE) -> Option<PathBuf> {
    let mut buf = vec![0u16; 260];
    loop {
        // SAFETY: buf has buf.len() u16 slots.
        let n = unsafe { GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) } as usize;
        if n == 0 {
            return None;
        }
        if n < buf.len() {
            buf.truncate(n);
            return Some(PathBuf::from(OsString::from_wide(&buf)));
        }
        if buf.len() >= 32 * 1024 {
            return None;
        }
        buf.resize(buf.len() * 2, 0);
    }
}

fn rising_edge(prev: bool, now: bool) -> bool {
    !prev && now
}

// Insert counts as held only while a window of this process is in the foreground.
fn insert_held(fg_pid: u32, own_pid: u32, async_state: i16) -> bool {
    fg_pid == own_pid && async_state < 0
}

// The hook may swallow Insert before the keyboard handler sees it, so poll it as well.
fn poll_insert() -> bool {
    // SAFETY: plain Win32 queries; the pid out pointer is valid.
    unsafe {
        let mut fg_pid = 0u32;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut fg_pid);
        insert_held(fg_pid, GetCurrentProcessId(), GetAsyncKeyState(VK_INSERT as i32))
    }
}

extern "C" fn on_keyboard(
    key: u32,
    _repeats: u16,
    _scan_code: u8,
    _is_extended: i32,
    _is_with_alt: i32,
    was_down_before: i32,
    is_up_now: i32,
) {
    match classify_key(key, was_down_before, is_up_now) {
        KeyAction::Reload => RELOAD.store(true, Ordering::Release),
        KeyAction::Dispatch(vk) => KEYS.push(vk),
        KeyAction::Ignore => {}
    }
}

// Pins the module (the hook keeps pointers into it) and returns its path.
fn pin_and_locate() -> Option<PathBuf> {
    let mut h: HMODULE = std::ptr::null_mut();
    let addr = a6_loader_main as *const () as *const u16;
    // SAFETY: addr lies inside this module; h is a valid out pointer.
    let ok = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
            addr,
            &mut h,
        )
    };
    if ok == 0 {
        return None;
    }
    module_file_name(h)
}

extern "C" fn a6_loader_main() {
    let Some(hook) = HOOK.get().copied() else { return };
    if catch_unwind(AssertUnwindSafe(|| run(hook))).is_err() {
        hook.log(&format!("[{LOADER_ID}] loader panicked; mods are no longer ticked"));
    }
}

struct Loop {
    host: Host<WinBackend>,
    root: PathBuf,
    seen: Vec<(String, Option<State>)>,
    hook: HookExports,
}

impl Loop {
    fn log(&self, msg: &str) {
        self.hook.log(&format!("[{LOADER_ID}] {msg}"));
    }

    // Starts every mod not yet known to the host; known ones are left alone.
    fn scan(&mut self) {
        let (found, skipped) = discover(&self.root);
        for s in skipped {
            self.log(&format!("skipped {}: {}", s.dir.display(), s.reason));
        }
        for f in found {
            let id = f.manifest.id.clone();
            if self.host.state(&id).is_some() {
                continue;
            }
            self.seen.push((id, None));
            self.host.add(f);
        }
    }

    fn report(&mut self) {
        for i in 0..self.seen.len() {
            let now = self.host.state(&self.seen[i].0);
            if now != self.seen[i].1.as_ref() {
                let now = now.cloned();
                self.log(&format!("{}: {now:?}", self.seen[i].0));
                self.seen[i].1 = now;
            }
        }
    }
}

fn run(hook: HookExports) {
    let log = |m: &str| hook.log(&format!("[{LOADER_ID}] {m}"));
    let Some(dll) = pin_and_locate() else {
        log("cannot pin loader module; not starting");
        return;
    };
    // SAFETY: the hook reports where the running game is loaded and its build.
    if !unsafe { gamelock::install(hook.game_base(), hook.game_version()) } {
        log("unknown game version: a lock left by a failed native is not released");
    }
    let stale = crate::paths::clean_stale(&std::env::temp_dir());
    if stale > 0 {
        log(&format!("removed {stale} stale temp copies"));
    }
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.to_path_buf()))
        .unwrap_or_default();
    let (base, warn) = loader_base(&dll, &std::env::temp_dir(), &exe_dir);
    if let Some(w) = warn {
        log(&format!("warning: {w}"));
    }
    let services = Arc::new(Mutex::new(Services::new(
        config_root(&base),
        Box::new(move |l: &str| hook.log(l)),
    )));
    if !api::install(services.clone()) {
        log("services already installed; not starting");
        return;
    }
    // SAFETY: on_keyboard matches KeyboardHandlerFn and lives forever (pinned).
    unsafe { (hook.keyboard_handler_register)(on_keyboard) };
    let root = mods_root(&base);
    log(&format!("mods root {}", root.display()));
    let mut lp = Loop {
        host: Host::new(WinBackend::new(services.clone()), LOADER_API),
        root,
        seen: Vec::new(),
        hook,
    };
    lp.scan();
    lp.report();
    let mut insert_prev = false;
    let mut reloaded: Option<Instant> = None;
    loop {
        let insert_now = poll_insert();
        if rising_edge(insert_prev, insert_now) {
            RELOAD.store(true, Ordering::Release);
        }
        insert_prev = insert_now;
        lp.host.tick_all();
        // One press comes twice, polled and as a key event: the later one is dropped.
        if RELOAD.swap(false, Ordering::AcqRel) && reloaded.is_none_or(|t| t.elapsed() >= RELOAD_PAUSE) {
            lp.log("reload");
            let start = Instant::now();
            lp.host.reload_all();
            lp.scan();
            lp.log(&format!("reload took {} ms", start.elapsed().as_millis()));
            reloaded = Some(Instant::now());
        }
        for vk in KEYS.take() {
            dispatch_key(&services, vk);
        }
        lp.report();
        if gamelock::take_freed() > 0 {
            lp.log("a native failed inside a mod and left the game locked: released");
        }
        // SAFETY: called from the script fiber registered via script_register.
        unsafe { (hook.script_wait)(0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rising_edge_fires_once_per_press() {
        assert!(rising_edge(false, true));
        assert!(!rising_edge(true, true));
        assert!(!rising_edge(true, false));
        assert!(!rising_edge(false, false));
    }

    #[test]
    fn insert_needs_foreground_and_down_bit() {
        assert!(insert_held(7, 7, i16::MIN));
        assert!(!insert_held(8, 7, i16::MIN));
        assert!(!insert_held(7, 7, 1));
        assert!(!insert_held(7, 7, 0));
    }
}
