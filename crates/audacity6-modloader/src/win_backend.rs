use std::collections::HashMap;
use std::ffi::CString;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use audacity6_modapi::abi::{ModInitFn, ModStopFn, ModTickFn, SYM_INIT, SYM_STOP, SYM_TICK};
use audacity6_modapi::discover::Found;
use audacity6_modapi::manifest::valid_id;
use windows_sys::Win32::Foundation::{FreeLibrary, GetLastError, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use crate::api::{API, LOADER_ID, lock};
use crate::guard::guarded_call;
use crate::paths::{pick_copy_path, resolve_entry};
use crate::services::Services;
use crate::lifecycle::{LoadedMod, ModBackend};

type RawProc = unsafe extern "system" fn() -> isize;

struct Module {
    init: ModInitFn,
    tick: Option<ModTickFn>,
    stop: Option<ModStopFn>,
    copy: PathBuf,
}

pub struct WinBackend {
    services: Arc<Mutex<Services>>,
    next: u32,
    modules: HashMap<usize, Module>,
}

fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}

fn symbol(h: HMODULE, name: &str) -> Option<RawProc> {
    let c = CString::new(name).ok()?;
    // SAFETY: h is a module loaded by this backend; c is NUL-terminated.
    unsafe { GetProcAddress(h, c.as_ptr().cast()) }
}

impl WinBackend {
    pub fn new(services: Arc<Mutex<Services>>) -> Self {
        WinBackend { services, next: 0, modules: HashMap::new() }
    }

    fn log(&self, msg: &str) {
        lock(&self.services).log(LOADER_ID, msg);
    }

    fn remove_copy(&self, copy: &Path) {
        if let Err(e) = fs::remove_file(copy) {
            self.log(&format!("cannot delete {}: {e}", copy.display()));
        }
    }

    fn free(&self, h: HMODULE, id: &str) {
        // FreeLibrary runs the mod's DllMain(DETACH): mod code, so guarded.
        // SAFETY: h was returned by LoadLibraryW and is freed once.
        match guarded_call(|| unsafe { FreeLibrary(h) }) {
            Ok(0) => self.log(&format!("FreeLibrary({id}) failed")),
            Ok(_) => {}
            Err(e) => self.log(&format!("FreeLibrary({id}) faulted: {e}")),
        }
    }
}

impl ModBackend for WinBackend {
    fn load(&mut self, found: &Found) -> Result<LoadedMod, String> {
        let id = found.manifest.id.as_str();
        if !valid_id(id) {
            return Err(format!("invalid id {id:?}"));
        }
        let src = resolve_entry(&found.dir, &found.manifest.entry)?;
        let copy = pick_copy_path(&std::env::temp_dir(), id, std::process::id(), &mut self.next)
            .ok_or_else(|| format!("no free temp slot for {id}"))?;
        if let Some(d) = copy.parent() {
            fs::create_dir_all(d).map_err(|e| format!("create {}: {e}", d.display()))?;
        }
        fs::copy(&src, &copy)
            .map_err(|e| format!("copy {} -> {}: {e}", src.display(), copy.display()))?;
        let w = wide(&copy);
        // LoadLibraryW runs the mod's DllMain(ATTACH): mod code, so guarded.
        // SAFETY: w is a NUL-terminated wide path.
        let h = match guarded_call(|| unsafe { (LoadLibraryW(w.as_ptr()), GetLastError()) }) {
            Ok((h, _)) if !h.is_null() => h,
            Ok((_, err)) => {
                self.remove_copy(&copy);
                return Err(format!("LoadLibraryW {} failed (error {err})", copy.display()));
            }
            Err(e) => return Err(format!("DllMain of {id} faulted: {e}")),
        };
        let Some(init) = symbol(h, SYM_INIT) else {
            self.free(h, id);
            self.remove_copy(&copy);
            return Err(format!("missing export {SYM_INIT}"));
        };
        // SAFETY: the mod ABI fixes these signatures (audacity6_modapi::abi).
        let (init, tick, stop) = unsafe {
            (
                std::mem::transmute::<RawProc, ModInitFn>(init),
                symbol(h, SYM_TICK).map(|f| std::mem::transmute::<RawProc, ModTickFn>(f)),
                symbol(h, SYM_STOP).map(|f| std::mem::transmute::<RawProc, ModStopFn>(f)),
            )
        };
        self.modules.insert(h as usize, Module { init, tick, stop, copy });
        Ok(LoadedMod { id: id.to_string(), handle: h as usize })
    }

    fn init(&mut self, m: &LoadedMod) -> Result<(), String> {
        let module = self.modules.get(&m.handle).ok_or("not loaded")?;
        let init = module.init;
        match guarded_call(|| init(&API)) {
            Ok(0) => Ok(()),
            Ok(code) => Err(format!("{SYM_INIT} returned {code}")),
            Err(e) => Err(format!("{SYM_INIT}: {e}")),
        }
    }

    fn tick(&mut self, m: &LoadedMod) -> Result<(), String> {
        match self.modules.get(&m.handle).and_then(|x| x.tick) {
            Some(tick) => guarded_call(|| tick()).map_err(|e| format!("{SYM_TICK}: {e}")),
            None => Ok(()),
        }
    }

    fn stop(&mut self, m: &LoadedMod) -> Result<(), String> {
        match self.modules.get(&m.handle).and_then(|x| x.stop) {
            Some(stop) => guarded_call(|| stop()).map_err(|e| format!("{SYM_STOP}: {e}")),
            None => Ok(()),
        }
    }

    fn log(&self, msg: &str) {
        WinBackend::log(self, msg);
    }

    fn release(&mut self, m: &LoadedMod) {
        lock(&self.services).release(&m.id);
    }

    fn unload(&mut self, m: LoadedMod) {
        // Callbacks point into the DLL: drop them before its code goes away.
        self.release(&m);
        if let Some(module) = self.modules.remove(&m.handle) {
            self.free(m.handle as HMODULE, &m.id);
            self.remove_copy(&module.copy);
        }
    }
}
