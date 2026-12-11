use std::panic::{AssertUnwindSafe, catch_unwind};

fn panic_message(p: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "panic".to_string()
    }
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
pub fn guarded<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(panic_message)
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
pub fn install_exception_guard() {}

pub fn guarded_call<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    install_exception_guard();
    guarded(f)
}

// Best effort: a faulting thread is rewound to the register state captured in
// `guarded` (setjmp-style) without running destructors of skipped frames.
// Stack overflow, heap corruption and faults with locks held are not covered.
#[cfg(all(windows, target_arch = "x86_64"))]
mod seh {
    use std::cell::Cell;
    use std::sync::Once;
    use windows_sys::Win32::Foundation::{
        EXCEPTION_ACCESS_VIOLATION, EXCEPTION_ILLEGAL_INSTRUCTION, EXCEPTION_INT_DIVIDE_BY_ZERO,
        EXCEPTION_PRIV_INSTRUCTION,
    };
    use windows_sys::Win32::System::Diagnostics::Debug::{
        AddVectoredExceptionHandler, CONTEXT, EXCEPTION_POINTERS, RtlCaptureContext,
    };

    const CONTINUE_EXECUTION: i32 = -1;
    const CONTINUE_SEARCH: i32 = 0;

    #[repr(C, align(16))]
    struct Aligned(CONTEXT);

    thread_local! {
        static ACTIVE: Cell<*const Aligned> = const { Cell::new(std::ptr::null()) };
        static FAULT: Cell<i32> = const { Cell::new(0) };
    }

    unsafe extern "system" fn handler(info: *mut EXCEPTION_POINTERS) -> i32 {
        let ctx = ACTIVE.try_with(Cell::get).unwrap_or(std::ptr::null());
        if ctx.is_null() {
            return CONTINUE_SEARCH;
        }
        // SAFETY: the OS passes valid pointers to the handler.
        let (rec, target) = unsafe { (&*(*info).ExceptionRecord, (*info).ContextRecord) };
        match rec.ExceptionCode {
            EXCEPTION_ACCESS_VIOLATION
            | EXCEPTION_ILLEGAL_INSTRUCTION
            | EXCEPTION_PRIV_INSTRUCTION
            | EXCEPTION_INT_DIVIDE_BY_ZERO => {
                let _ = FAULT.try_with(|f| f.set(rec.ExceptionCode));
                // SAFETY: ctx points into the live `guarded` frame of this thread.
                unsafe { *target = (*ctx).0 };
                CONTINUE_EXECUTION
            }
            _ => CONTINUE_SEARCH,
        }
    }

    // Registered last (First = 0). Inside a guard, access violations the game or OS
    // would handle itself (probes, __try) are still taken over. Never removed, so the
    // loader cdylib must not be unloaded. A fault during panic unwinding can poison
    // panic state.
    pub fn install() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            // SAFETY: handler matches PVECTORED_EXCEPTION_HANDLER.
            unsafe { AddVectoredExceptionHandler(0, Some(handler)) };
        });
    }

    struct Restore(*const Aligned);

    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = ACTIVE.try_with(|a| a.set(self.0));
        }
    }

    #[inline(never)]
    pub fn guarded<R>(f: impl FnOnce() -> R) -> Result<R, String> {
        // f is moved once on the normal pass; the fault pass must not drop it again.
        let f = std::mem::ManuallyDrop::new(f);
        // SAFETY: CONTEXT is plain data.
        let mut ctx: Aligned = unsafe { std::mem::zeroed() };
        let _restore = Restore(ACTIVE.with(Cell::get));
        // SAFETY: ctx is valid and outlives every use by the handler.
        unsafe { RtlCaptureContext(&mut ctx.0) };
        // The handler rewinds here behind the optimizer's back: read through memory.
        let code = FAULT.with(|c| {
            let p = c.as_ptr();
            // SAFETY: p points at the live thread-local cell.
            unsafe {
                let v = std::ptr::read_volatile(p);
                std::ptr::write_volatile(p, 0);
                v
            }
        });
        if code != 0 {
            return Err(format!("exception 0x{:08X}", code as u32));
        }
        ACTIVE.with(|a| a.set(&raw const ctx));
        let f = std::mem::ManuallyDrop::into_inner(f);
        super::catch_unwind(super::AssertUnwindSafe(f)).map_err(super::panic_message)
    }
}

#[cfg(all(windows, target_arch = "x86_64"))]
pub fn install_exception_guard() {
    seh::install();
}

#[cfg(all(windows, target_arch = "x86_64"))]
pub fn guarded<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    seh::guarded(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_becomes_err() {
        let e = guarded(|| -> u32 { panic!("boom {}", 7) }).unwrap_err();
        assert!(e.contains("boom 7"), "{e}");
    }

    #[test]
    fn ok_passes_value() {
        assert_eq!(guarded(|| 42), Ok(42));
    }

    #[test]
    fn nested_guard_ok() {
        let r = guarded(|| guarded(|| -> u32 { panic!("inner") }).is_err());
        assert_eq!(r, Ok(true));
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn access_violation_becomes_err() {
        install_exception_guard();
        let r = guarded(|| unsafe { std::ptr::write_volatile(8 as *mut u32, 1) });
        let e = r.unwrap_err();
        assert!(e.contains("0xC0000005"), "{e}");
        assert_eq!(guarded(|| 1), Ok(1));
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn nested_access_violation_keeps_outer_working() {
        install_exception_guard();
        let r = guarded(|| {
            let inner = guarded(|| unsafe { std::ptr::write_volatile(8 as *mut u32, 1) });
            (inner.is_err(), guarded(|| 5))
        });
        assert_eq!(r, Ok((true, Ok(5))));
        assert_eq!(guarded(|| 2), Ok(2));
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn fault_does_not_double_drop_closure() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DROPS: AtomicUsize = AtomicUsize::new(0);
        struct D;
        impl Drop for D {
            fn drop(&mut self) {
                DROPS.fetch_add(1, Ordering::SeqCst);
            }
        }
        install_exception_guard();
        let d = D;
        let r = guarded(move || {
            let _d = &d;
            unsafe { std::ptr::write_volatile(8 as *mut u32, 1) }
        });
        assert!(r.is_err());
        // frames skipped by the fault never run destructors: exactly 0 drops, never 2
        assert_eq!(DROPS.load(Ordering::SeqCst), 0);
    }
}
