// Nearly every native takes one lock of the game and has no cleanup for faults: a
// native that faults leaves it held, and the game hangs until its own watchdog
// ends it. After each call into a mod the lock is brought back to its depth before.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

const BUILD: u32 = 1_794_606_036; // 1.0.2.1
const LOCK: usize = 0xAAD_44E0;
const UNLOCK: usize = 0x4D9_DAB0;
const TLS_THREAD_ID: usize = 0x1454;
const DEPTH: usize = 0x10;
const NO_ID: u32 = u32::MAX;
const UNLOCK_CODE: [u8; 28] = [
    0x48, 0x8B, 0x01, 0xFF, 0x49, 0x10, 0x75, 0x2A, 0x49, 0xB8, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0x44, 0x8D,
    0x48, 0xFF, 0x48, 0x89, 0xC2, 0x4D, 0x09, 0xC1,
];
const MAX_DEPTH: u32 = 64;

static GAME: OnceLock<GameLock> = OnceLock::new();
static FREED: AtomicU32 = AtomicU32::new(0);

struct GameLock {
    lock: usize,
    unlock: unsafe extern "C" fn(usize),
    thread_id: fn() -> u32,
}

impl GameLock {
    // How often this thread holds the lock. The owner's id is in the upper half.
    fn depth(&self) -> u32 {
        let me = (self.thread_id)();
        // SAFETY: the lock is mapped for as long as the game runs.
        let (owner, depth) = unsafe {
            (AtomicU64::from_ptr(self.lock as *mut u64), AtomicU32::from_ptr((self.lock + DEPTH) as *mut u32))
        };
        if me == NO_ID || (owner.load(Ordering::Acquire) >> 32) as u32 != me {
            return 0;
        }
        depth.load(Ordering::Relaxed)
    }

    fn release_to(&self, before: u32) -> bool {
        let mut freed = false;
        for _ in 0..MAX_DEPTH {
            if self.depth() <= before {
                break;
            }
            // SAFETY: this thread holds the lock, as just checked.
            unsafe { (self.unlock)(self.lock) };
            freed = true;
        }
        freed
    }
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn game_thread_id() -> u32 {
    // SAFETY: gs:[0x58] is the TLS array; the game is the program, so slot 0 is its
    // block, and every game thread has one.
    unsafe {
        let slots: *const usize;
        std::arch::asm!("mov {}, gs:[0x58]", out(reg) slots, options(nostack, readonly, preserves_flags));
        if slots.is_null() || *slots == 0 {
            return NO_ID;
        }
        ((*slots + TLS_THREAD_ID) as *const u32).read_volatile()
    }
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn game_thread_id() -> u32 {
    NO_ID
}

/// Only for the known build with the expected code; `false`: nothing is released.
///
/// # Safety
/// `base` is where the game with time stamp `build` is loaded.
pub unsafe fn install(base: usize, build: u32) -> bool {
    if base < 0x1_0000 || build != BUILD {
        return false;
    }
    let at = base + UNLOCK;
    // SAFETY: inside the image of this build.
    if unsafe { std::slice::from_raw_parts(at as *const u8, UNLOCK_CODE.len()) } != UNLOCK_CODE {
        return false;
    }
    // SAFETY: the bytes above are the function.
    let unlock = unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(usize)>(at) };
    GAME.set(GameLock { lock: base + LOCK, unlock, thread_id: game_thread_id }).is_ok()
}

pub fn depth() -> u32 {
    GAME.get().map_or(0, GameLock::depth)
}

pub fn release_to(before: u32) {
    if GAME.get().is_some_and(|g| g.release_to(before)) {
        FREED.fetch_add(1, Ordering::Relaxed);
    }
}

/// How often a lock had to be released since the last question.
pub fn take_freed() -> u32 {
    FREED.swap(0, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct Fake {
        owner: u64,
        pad: u64,
        depth: u32,
    }

    // As the game's: the last step gives the lock back.
    unsafe extern "C" fn unlock(at: usize) {
        let f = unsafe { &mut *(at as *mut Fake) };
        f.depth -= 1;
        if f.depth == 0 {
            f.owner = u64::from(NO_ID) << 32;
        }
    }

    fn lock(f: &mut Fake) -> GameLock {
        GameLock { lock: std::ptr::from_mut(f) as usize, unlock, thread_id: || 7 }
    }

    #[test]
    fn a_lock_left_behind_is_released_to_the_depth_before() {
        let mut f = Fake { owner: 7 << 32 | 1, pad: 0, depth: 3 };
        let l = lock(&mut f);
        assert!(l.release_to(1));
        assert_eq!(l.depth(), 1);
        assert!(!l.release_to(1));
        assert!(l.release_to(0));
        assert_eq!((f.owner >> 32, f.depth), (u64::from(NO_ID), 0));
    }

    #[test]
    fn the_lock_of_another_thread_is_left_alone() {
        let mut f = Fake { owner: 8 << 32 | 1, pad: 0, depth: 2 };
        assert!(!lock(&mut f).release_to(0));
        assert_eq!(f.depth, 2);
    }

    #[test]
    fn other_builds_are_refused() {
        // SAFETY: refused before anything is read.
        unsafe {
            assert!(!install(0x1_4000_0000, BUILD + 1));
            assert!(!install(0, BUILD));
        }
        assert_eq!((depth(), take_freed()), (0, 0));
    }
}
