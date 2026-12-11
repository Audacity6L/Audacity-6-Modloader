//! Pluggable [`NativeBackend`] abstraction so identical Rust scripts run on:
//! 1. Live GTA VI via `AudacityHook.dll` / `ViceHook.dll` ([`HookBackend`]),
//! 2. Headless FiveM-style servers / RPC bridges / tests ([`ServerBackend`]),
//! 3. Any future GTA VI PC native invoker implementing [`NativeBackend`].

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use audacity6_offsets::HookExports;
use audacity6_types::{FromVmCells, IntoVmCells, NativeId};

/// Result buffer returned by the GTA VI Script VM (`nativeCall` returns up to 16 cells).
pub type ReturnCells = [u64; 16];

/// Backend interface that executes a 64-bit GTA VI native call.
pub trait NativeBackend: Send + Sync {
    /// Executes native `id` with encoded 64-bit `args` cells and returns the 16-cell output buffer.
    fn call(&self, id: NativeId, args: &[u64]) -> ReturnCells;

    /// Returns `true` if native `id` is bound/supported by this backend.
    fn exists(&self, id: NativeId) -> bool;

    /// Yields the current script thread for `ms` milliseconds (`WAIT(ms)`).
    fn wait(&self, ms: u32) {
        if ms > 0 {
            std::thread::sleep(Duration::from_millis(u64::from(ms)));
        } else {
            std::thread::yield_now();
        }
    }
}

/// Live in-game backend backed by `AudacityHook.dll` / `ViceHook.dll`.
pub struct HookBackend {
    exports: HookExports,
}

impl HookBackend {
    /// Connects to the currently loaded `AudacityHook.dll` or `ViceHook.dll`.
    pub fn connect() -> Result<Self, audacity6_offsets::HookError> {
        Ok(Self {
            exports: HookExports::resolve_loaded()?,
        })
    }

    /// Returns the underlying [`HookExports`] table.
    pub fn exports(&self) -> &HookExports {
        &self.exports
    }
}

impl NativeBackend for HookBackend {
    #[inline]
    fn call(&self, id: NativeId, args: &[u64]) -> ReturnCells {
        let mut out = [0u64; 16];
        unsafe {
            (self.exports.native_init)(id);
            for &cell in args {
                (self.exports.native_push64)(cell);
            }
            let ret_ptr = (self.exports.native_call)();
            if !ret_ptr.is_null() {
                std::ptr::copy_nonoverlapping(ret_ptr, out.as_mut_ptr(), 16);
            }
        }
        out
    }

    #[inline]
    fn exists(&self, id: NativeId) -> bool {
        unsafe { (self.exports.native_exists)(id) != 0 }
    }

    #[inline]
    fn wait(&self, ms: u32) {
        unsafe { (self.exports.script_wait)(ms) }
    }
}

/// Recorded native invocation for server-side auditing, RPC forwarding, or tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeCallRecord {
    pub id: NativeId,
    pub args: Vec<u64>,
    pub result: ReturnCells,
}

type NativeHandlerFn = Arc<dyn Fn(NativeId, &[u64]) -> ReturnCells + Send + Sync>;

/// Server / headless backend for FiveM-style Rust server scripts and RPC forwarding.
///
/// Custom server handlers can be registered per native ID (or via a global fallback
/// forwarder that sends client-only natives over network RPC).
#[derive(Default)]
pub struct ServerBackend {
    handlers: RwLock<HashMap<NativeId, NativeHandlerFn>>,
    fallback: RwLock<Option<NativeHandlerFn>>,
    history: RwLock<Vec<NativeCallRecord>>,
    record_history: RwLock<bool>,
}

impl ServerBackend {
    /// Creates a new headless server backend.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enables or disables recording of invoked native calls (useful for RPC batching and tests).
    pub fn set_recording(&self, enabled: bool) {
        *self.record_history.write().expect("lock poisoned") = enabled;
    }

    /// Registers a server-side implementation for a specific 64-bit native ID.
    pub fn register_native<F>(&self, id: NativeId, handler: F)
    where
        F: Fn(NativeId, &[u64]) -> ReturnCells + Send + Sync + 'static,
    {
        self.handlers
            .write()
            .expect("lock poisoned")
            .insert(id, Arc::new(handler));
    }

    /// Registers a fallback handler invoked when no per-ID handler exists (e.g. RPC client forwarder).
    pub fn set_fallback<F>(&self, handler: F)
    where
        F: Fn(NativeId, &[u64]) -> ReturnCells + Send + Sync + 'static,
    {
        *self.fallback.write().expect("lock poisoned") = Some(Arc::new(handler));
    }

    /// Drains all recorded native calls since the last drain.
    pub fn drain_history(&self) -> Vec<NativeCallRecord> {
        let mut guard = self.history.write().expect("lock poisoned");
        std::mem::take(&mut *guard)
    }
}

impl NativeBackend for ServerBackend {
    fn call(&self, id: NativeId, args: &[u64]) -> ReturnCells {
        let result = if let Some(handler) = self.handlers.read().expect("lock poisoned").get(&id).cloned()
        {
            handler(id, args)
        } else if let Some(fallback) = self.fallback.read().expect("lock poisoned").clone() {
            fallback(id, args)
        } else {
            [0u64; 16]
        };

        if *self.record_history.read().expect("lock poisoned") {
            self.history.write().expect("lock poisoned").push(NativeCallRecord {
                id,
                args: args.to_vec(),
                result,
            });
        }
        result
    }

    fn exists(&self, id: NativeId) -> bool {
        self.handlers.read().expect("lock poisoned").contains_key(&id)
            || self.fallback.read().expect("lock poisoned").is_some()
    }
}

fn backend_slot() -> &'static RwLock<Arc<dyn NativeBackend>> {
    static BACKEND: OnceLock<RwLock<Arc<dyn NativeBackend>>> = OnceLock::new();
    BACKEND.get_or_init(|| {
        #[cfg(windows)]
        if let Ok(hook) = HookBackend::connect() {
            return RwLock::new(Arc::new(hook));
        }
        RwLock::new(Arc::new(ServerBackend::new()))
    })
}

/// Installs the global active [`NativeBackend`] (e.g., `ServerBackend` or `HookBackend`).
pub fn set_backend(backend: Arc<dyn NativeBackend>) {
    *backend_slot().write().expect("backend lock poisoned") = backend;
}

/// Returns a handle to the active [`NativeBackend`].
pub fn active_backend() -> Arc<dyn NativeBackend> {
    backend_slot().read().expect("backend lock poisoned").clone()
}

/// Invokes a GTA VI native by its 64-bit ID with pre-encoded VM cells.
#[inline]
pub fn invoke_raw(id: NativeId, args: &[u64]) -> ReturnCells {
    active_backend().call(id, args)
}

/// Typed native invocation matching `vh::invoke<R>(id, args...)` in `nativecaller.h`.
#[inline]
pub fn invoke<R: FromVmCells>(id: NativeId, push_args: impl FnOnce(&mut Vec<u64>)) -> R {
    let mut cells = Vec::with_capacity(8);
    push_args(&mut cells);
    let ret = invoke_raw(id, &cells);
    R::from_cells(&ret)
}

/// Helper to push a single [`IntoVmCells`] argument into a cell buffer.
#[inline]
pub fn push_arg<T: IntoVmCells>(buf: &mut Vec<u64>, val: &T) {
    val.push_cells(|c| buf.push(c));
}

/// Returns `true` if native `id` exists on the active backend.
#[inline]
pub fn native_exists(id: NativeId) -> bool {
    active_backend().exists(id)
}

/// FiveM `Citizen.Wait(ms)` / ScriptHook `WAIT(ms)`.
#[inline]
pub fn wait(ms: u32) {
    active_backend().wait(ms);
}
