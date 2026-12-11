//! Structured game offsets converted from `Audacity6` (`audacity6-game`,
//! `audacity6-loader`, `audacity6-gpu` / `fsr_4k`) and `mods/AudacityHook.log`.

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// Identifies a specific GTA VI binary build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuildFingerprint {
    pub label: &'static str,
    pub platform: &'static str,
    /// PE header TimeDateStamp (`1794606036` for Xbox Series 1.0.2.1).
    pub pe_timestamp: u32,
    /// BLAKE3 hash of the original executable (`audacity6-game::KnownBuild`).
    pub blake3: &'static str,
}

/// Script-thread hook offsets (`mods/AudacityHook.log`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptHookOffsets {
    /// Native handler RVA used as the script VM tick hook (`PLAYER_PED_ID`).
    pub player_ped_id_tick: usize,
}

/// UI prompt icon-movie hook offsets (`Audacity6/crates/audacity6-game/src/lib.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiPromptOffsets {
    /// Pointer through which the UI runtime calls the movie address builder.
    pub movie_address_builder: usize,
    /// Function assigning C text into a UI runtime string.
    pub string_assign: usize,
}

/// Frame-rate & simulation step offsets (`Audacity6/crates/audacity6-loader/src/frame_rate.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameRateOffsets {
    /// Computed frame time in microseconds (`+0x98f84ac`).
    pub frame_us: usize,
    /// Frame limiter active flag (`+0x7453ec9`).
    pub limiter_on: usize,
    /// Simulation timers array (`TIMERS` in `frame_rate.rs`).
    pub timers: [usize; 7],
    /// Frame interval lookup table (`+0x61ece60`).
    pub interval_table: usize,
    /// Graphics settings apply functions (`+0x1e0fb30`, `+0x22434a0`).
    pub settings_apply_fns: [usize; 2],
    /// Frame limiter function (`+0x120530`).
    pub frame_limiter_fn: usize,
    /// Script FPS getter (`+0x3eaf5d0`).
    pub script_fps_fn: usize,
    /// Simulation timer query (`+0x22264d0`) and step (`+0x2226040`).
    pub sim_timer_query_fn: usize,
    pub sim_step_fn: usize,
    /// Minimum simulation step rate source (`+0x6849844`, `+0x2241fd0`).
    pub sim_min_step_addr: usize,
    pub sim_rate_fn: usize,
    /// Instruction patch sites for custom FPS limits.
    pub load_sites: [usize; 2],
    pub sim_rate_site: usize,
}

impl FrameRateOffsets {
    /// Converts a target frame rate (1..=1000, or 0 = unlimited) into title frame microseconds.
    #[inline]
    pub fn title_frame_us(rate: u32) -> u32 {
        let clamped = if rate == 0 || rate >= 1000 { 1000 } else { rate };
        (1_000_000.0_f32 / clamped as f32) as u32
    }

    /// Computes the title's `SetFrameIntervalX` interval in microseconds (60 Hz or 120 Hz).
    #[inline]
    pub fn title_interval_us(rate: u32, display_120hz: bool) -> u32 {
        const TABLE: [[u32; 5]; 2] = [
            [16667, 16667, 33333, 50000, 66667],
            [8333, 8333, 16667, 25000, 33333],
        ];
        let fps = (1_000_000.0_f32 / Self::title_frame_us(rate) as f32) as u32 & 0xffff;
        let display = if display_120hz { 120 } else { 60 };
        let index = if fps <= display { (display / fps.max(1)).min(4) } else { 1 };
        TABLE[usize::from(display_120hz)][index as usize]
    }

    /// Reads live frame microseconds from a mapped game image base, if `frame_us != 0`.
    ///
    /// # Safety
    /// `image_base` must point to a valid mapped GTA VI image matching this build.
    #[inline]
    pub unsafe fn read_frame_us(&self, image_base: usize) -> Option<u32> {
        if image_base == 0 || self.frame_us == 0 {
            return None;
        }
        let ptr = (image_base + self.frame_us) as *const u32;
        Some(unsafe { ptr.read_volatile() })
    }

    /// Reads whether the title's internal QPC frame limiter is active.
    ///
    /// # Safety
    /// `image_base` must point to a valid mapped GTA VI image matching this build.
    #[inline]
    pub unsafe fn is_limiter_on(&self, image_base: usize) -> Option<bool> {
        if image_base == 0 || self.limiter_on == 0 {
            return None;
        }
        let ptr = (image_base + self.limiter_on) as *const u8;
        Some(unsafe { ptr.read_volatile() } != 0)
    }
}

/// Resolution, upscaler, and back-buffer offsets (`Audacity6/crates/audacity6-loader/src/resolution.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolutionOffsets {
    pub set_screen_size_fn: usize,
    pub screen_width_addr: usize,
    pub screen_height_addr: usize,
    pub height_changed_fn: usize,
    pub output_patch_site: usize,
    pub pool_check_site: usize,
    pub display_mode_table: usize,
    pub upscaler_picker_fn: usize,
    pub own_upscaler_scale_site: usize,
    pub ffx_scale_fn: usize,
    pub supported_modes: [(u32, u32); 5],
}

impl ResolutionOffsets {
    /// Reads the current live screen dimensions `(width, height)` from a mapped game image.
    ///
    /// # Safety
    /// `image_base` must point to a valid mapped GTA VI image matching this build.
    #[inline]
    pub unsafe fn read_screen_size(&self, image_base: usize) -> Option<(u32, u32)> {
        if image_base == 0 || self.screen_width_addr == 0 || self.screen_height_addr == 0 {
            return None;
        }
        let w = unsafe { ((image_base + self.screen_width_addr) as *const u32).read_volatile() };
        let h = unsafe { ((image_base + self.screen_height_addr) as *const u32).read_volatile() };
        Some((w, h))
    }
}

/// Series X 4K FSR dispatch offsets (`Audacity6/apps/audacity6/src/fsr_4k.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fsr4kOffsets {
    pub sdr_mode_addr: usize,
    pub fsr_scene_scale_addr: usize,
    pub picker_at: usize,
    pub render_size_branch: usize,
    pub native_load: usize,
    pub quality_load: usize,
}

/// Complete set of engine offsets for a specific GTA VI build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildOffsets {
    pub fingerprint: BuildFingerprint,
    pub script_hook: ScriptHookOffsets,
    pub ui_prompts: UiPromptOffsets,
    pub frame_rate: FrameRateOffsets,
    pub resolution: ResolutionOffsets,
    pub fsr_4k: Fsr4kOffsets,
}

impl BuildOffsets {
    /// Resolves a relative RVA offset against a runtime image base address.
    #[inline]
    pub const fn resolve(&self, image_base: usize, rva: usize) -> usize {
        image_base.wrapping_add(rva)
    }
}

/// Verified offsets for `game_scarlett_master.exe` v1.0.2.1 (Xbox Series master under Audacity6).
pub const XBOX_SERIES_1_0_2_1: BuildOffsets = BuildOffsets {
    fingerprint: BuildFingerprint {
        label: "Xbox Series master 1.0.2.1",
        platform: "scarlett-x64",
        pe_timestamp: 1794606036,
        blake3: "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
    },
    script_hook: ScriptHookOffsets {
        player_ped_id_tick: 0x0450_4480,
    },
    ui_prompts: UiPromptOffsets {
        movie_address_builder: 0x062f_3388,
        string_assign: 0x00eb_ba60,
    },
    frame_rate: FrameRateOffsets {
        frame_us: 0x098f_84ac,
        limiter_on: 0x0745_3ec9,
        timers: [
            0x0a94_3788,
            0x0856_c6b4,
            0x0abb_ef40,
            0x0a95_8358,
            0x0a95_8380,
            0x074f_a558,
            0x0a94_3768,
        ],
        interval_table: 0x061e_ce60,
        settings_apply_fns: [0x01e0_fb30, 0x0224_34a0],
        frame_limiter_fn: 0x0012_0530,
        script_fps_fn: 0x03ea_f5d0,
        sim_timer_query_fn: 0x0222_64d0,
        sim_step_fn: 0x0222_6040,
        sim_min_step_addr: 0x0684_9844,
        sim_rate_fn: 0x0224_1fd0,
        load_sites: [0x01e0_fc62, 0x0224_359a],
        sim_rate_site: 0x0224_1fdb,
    },
    resolution: ResolutionOffsets {
        set_screen_size_fn: 0x0247_8130,
        screen_width_addr: 0x0a94_38cc,
        screen_height_addr: 0x0a94_38d0,
        height_changed_fn: 0x00d8_c3a0,
        output_patch_site: 0x0224_352b,
        pool_check_site: 0x0247_af25,
        display_mode_table: 0x0615_c0c0,
        upscaler_picker_fn: 0x007e_93f0,
        own_upscaler_scale_site: 0x028f_1e78,
        ffx_scale_fn: 0x028e_f680,
        supported_modes: [
            (1280, 720),
            (1664, 936),
            (1920, 1080),
            (2560, 1440),
            (3840, 2160),
        ],
    },
    fsr_4k: Fsr4kOffsets {
        sdr_mode_addr: 0x0615_c100,
        fsr_scene_scale_addr: 0x0615_d95c,
        picker_at: 0x007e_9421,
        render_size_branch: 0x028e_f69a,
        native_load: 0x028e_f6a8,
        quality_load: 0x028e_f6b2,
    },
};

/// Thread-safe registry of known game builds so PC releases and updates can be
/// registered dynamically without recompiling scripts.
pub struct OffsetRegistry {
    by_timestamp: RwLock<HashMap<u32, BuildOffsets>>,
}

impl OffsetRegistry {
    fn new_with_defaults() -> Self {
        let mut map = HashMap::new();
        map.insert(XBOX_SERIES_1_0_2_1.fingerprint.pe_timestamp, XBOX_SERIES_1_0_2_1);
        Self {
            by_timestamp: RwLock::new(map),
        }
    }

    /// Global singleton registry pre-populated with [`XBOX_SERIES_1_0_2_1`].
    pub fn global() -> &'static Self {
        static REGISTRY: OnceLock<OffsetRegistry> = OnceLock::new();
        REGISTRY.get_or_init(Self::new_with_defaults)
    }

    /// Registers or updates offsets for a build (e.g., when GTA VI PC launches).
    pub fn register(&self, offsets: BuildOffsets) {
        let mut guard = self.by_timestamp.write().expect("offset registry lock poisoned");
        guard.insert(offsets.fingerprint.pe_timestamp, offsets);
    }

    /// Looks up build offsets by PE timestamp (`getGameVersion()`).
    pub fn by_version(&self, pe_timestamp: u32) -> Option<BuildOffsets> {
        let guard = self.by_timestamp.read().expect("offset registry lock poisoned");
        guard.get(&pe_timestamp).copied()
    }

    /// Looks up build offsets by executable BLAKE3 hex digest.
    pub fn by_blake3(&self, blake3_hex: &str) -> Option<BuildOffsets> {
        let guard = self.by_timestamp.read().expect("offset registry lock poisoned");
        guard
            .values()
            .find(|b| b.fingerprint.blake3.eq_ignore_ascii_case(blake3_hex))
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_build_is_registered() {
        let reg = OffsetRegistry::global();
        let b = reg.by_version(1794606036).expect("Xbox 1.0.2.1 build missing");
        assert_eq!(b.script_hook.player_ped_id_tick, 0x450_4480);
        assert_eq!(b.ui_prompts.movie_address_builder, 0x62f_3388);
        assert_eq!(b.frame_rate.frame_us, 0x98f_84ac);
        assert_eq!(b.resolution.screen_height_addr, 0xa94_38d0);
        assert!(reg
            .by_blake3("B99F876B74D4A77F03AF5F878223B27BD647B5C35A79D5DECD9F716504239E93")
            .is_some());
    }

    #[test]
    fn frame_rate_math_matches_victory() {
        assert_eq!(FrameRateOffsets::title_frame_us(30), 33333);
        assert_eq!(FrameRateOffsets::title_frame_us(60), 16666);
        assert_eq!(FrameRateOffsets::title_interval_us(60, false), 16667);
        assert_eq!(FrameRateOffsets::title_interval_us(30, true), 33333);
    }
}
