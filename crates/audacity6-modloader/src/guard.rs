use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::gamelock;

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

/// For calls into a mod: also gives back what a faulted native left locked.
pub fn guarded_call<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    let depth = gamelock::depth();
    let result = guarded(f);
    gamelock::release_to(depth);
    result
}

// A frame-based handler (what `__try` compiles to), not a vectored one: handlers
// nearer to the fault come first, above all the hook's own guard around every native.
// Skipped frames do not run their destructors. Stack overflow, heap corruption and
// faults on threads of the mod itself are not covered.
#[cfg(all(windows, target_arch = "x86_64"))]
mod seh {
    use std::any::Any;
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{
        EXCEPTION_ACCESS_VIOLATION, EXCEPTION_ILLEGAL_INSTRUCTION, EXCEPTION_INT_DIVIDE_BY_ZERO,
        EXCEPTION_PRIV_INSTRUCTION,
    };
    use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD};

    const CONTINUE_SEARCH: i32 = 1;
    // EXCEPTION_UNWINDING | EXIT_UNWIND | TARGET_UNWIND | COLLIDED_UNWIND
    const UNWINDING: u32 = 0x66;

    // The start of DISPATCHER_CONTEXT.
    #[repr(C)]
    struct Dispatcher {
        control_pc: u64,
        image_base: u64,
        function: *mut c_void,
        frame: u64,
        target_ip: u64,
        context: *mut CONTEXT,
        handler: *mut c_void,
        data: *mut c_void,
        history: *mut c_void,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn RtlUnwindEx(
            frame: *const c_void,
            target: *const c_void,
            record: *const EXCEPTION_RECORD,
            value: *const c_void,
            context: *const CONTEXT,
            history: *const c_void,
        );
    }

    // Calls run(data): 0, or the code of the exception that ended it.
    std::arch::global_asm!(
        ".globl a6_guard_call",
        ".def a6_guard_call; .scl 2; .type 32; .endef",
        ".seh_proc a6_guard_call",
        "a6_guard_call:",
        "sub rsp, 40",
        ".seh_stackalloc 40",
        ".seh_endprologue",
        ".seh_handler {handler}, @except",
        "call rdx",
        "xor eax, eax",
        ".globl a6_guard_landing",
        "a6_guard_landing:",
        "add rsp, 40",
        "ret",
        ".seh_endproc",
        handler = sym handler,
    );

    unsafe extern "C-unwind" {
        fn a6_guard_call(data: *mut c_void, run: unsafe extern "C-unwind" fn(*mut c_void)) -> i32;
        fn a6_guard_landing();
    }

    unsafe extern "C" fn handler(
        record: *const EXCEPTION_RECORD,
        frame: *const c_void,
        _context: *mut CONTEXT,
        dispatcher: *const Dispatcher,
    ) -> i32 {
        // SAFETY: the OS passes valid pointers to a language handler.
        let (code, flags) = unsafe { ((*record).ExceptionCode, (*record).ExceptionFlags) };
        let ours = matches!(
            code,
            EXCEPTION_ACCESS_VIOLATION
                | EXCEPTION_ILLEGAL_INSTRUCTION
                | EXCEPTION_PRIV_INSTRUCTION
                | EXCEPTION_INT_DIVIDE_BY_ZERO
        );
        if ours && flags & UNWINDING == 0 {
            // SAFETY: as __C_specific_handler does it; ends in a6_guard_landing with the
            // stack of a6_guard_call and `code` in eax. Does not return.
            unsafe {
                RtlUnwindEx(
                    frame,
                    a6_guard_landing as *const c_void,
                    record,
                    code as u32 as usize as *const c_void,
                    (*dispatcher).context,
                    (*dispatcher).history,
                );
            }
        }
        CONTINUE_SEARCH
    }

    struct Job<F, R> {
        f: Option<F>,
        out: Option<Result<R, Box<dyn Any + Send>>>,
    }

    unsafe extern "C-unwind" fn run<F: FnOnce() -> R, R>(data: *mut c_void) {
        // SAFETY: `guarded` passes its live job of these types.
        let job = unsafe { &mut *data.cast::<Job<F, R>>() };
        if let Some(f) = job.f.take() {
            job.out = Some(super::catch_unwind(super::AssertUnwindSafe(f)));
        }
    }

    #[inline(never)]
    pub fn guarded<F: FnOnce() -> R, R>(f: F) -> Result<R, String> {
        let mut job = Job { f: Some(f), out: None };
        let data = (&raw mut job).cast::<c_void>();
        // SAFETY: `run` gets the job it was made for, which outlives the call.
        let code = unsafe { a6_guard_call(data, run::<F, R>) };
        // SAFETY: a live local; volatile because `run` wrote it through the raw address.
        let out = unsafe { std::ptr::read_volatile(&raw const job.out) };
        std::mem::forget(job);
        match out {
            Some(r) if code == 0 => r.map_err(super::panic_message),
            other => {
                std::mem::forget(other);
                Err(format!("exception 0x{:08X}", code as u32))
            }
        }
    }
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
        let r = guarded(|| unsafe { std::ptr::write_volatile(8 as *mut u32, 1) });
        let e = r.unwrap_err();
        assert!(e.contains("0xC0000005"), "{e}");
        assert_eq!(guarded(|| 1), Ok(1));
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn nested_access_violation_keeps_outer_working() {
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
        let d = D;
        let r = guarded(move || {
            let _d = &d;
            unsafe { std::ptr::write_volatile(8 as *mut u32, 1) }
        });
        assert!(r.is_err());
        // frames skipped by the fault never run destructors: exactly 0 drops, never 2
        assert_eq!(DROPS.load(Ordering::SeqCst), 0);
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn a_guard_nearer_to_the_fault_wins() {
        // As the hook's guard around a native: the mod goes on after it.
        let r = guarded(|| {
            let native = guarded(|| unsafe { std::ptr::read_volatile((1u64 << 63) as *const u32) });
            (native.is_err(), 5)
        });
        assert_eq!(r, Ok((true, 5)));
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn faults_deep_in_a_mod_and_many_in_a_row_are_caught() {
        #[inline(never)]
        fn deep(n: u32) -> u32 {
            let keep = [n; 64];
            if n == 0 {
                return unsafe { std::ptr::read_volatile(8 as *const u32) };
            }
            deep(n - 1) + std::hint::black_box(keep)[(n % 64) as usize]
        }
        for i in 0..2000 {
            assert!(guarded(|| deep(i % 50)).is_err());
            assert_eq!(guarded(|| i), Ok(i));
        }
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn a_fault_on_a_fresh_thread_is_caught() {
        let r = std::thread::spawn(|| guarded(|| unsafe { std::ptr::write_volatile(8 as *mut u32, 1) }).is_err()).join();
        assert!(r.unwrap());
    }
}
