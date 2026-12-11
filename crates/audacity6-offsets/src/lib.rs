//! Build-specific game offsets and runtime hook ABI for GTA VI.
//!
//! This crate converts every hardcoded memory offset, patch site, and DLL hook
//! export across `Audacity6` (`audacity6-game`, `audacity6-loader`, `fsr_4k`) and
//! `mods/SDK` (`AudacityHook.dll` / `ViceHook.dll`) into structured Rust types,
//! build-indexed registries, and safe wrapper functions.
//!
//! When GTA VI launches on PC, register a new [`BuildOffsets`] entry in
//! [`OffsetRegistry`] (or resolve via signature scan) without touching any
//! gameplay/server scripts.

pub mod builds;
pub mod hook_abi;
pub mod scanner;

pub use builds::{
    BuildFingerprint, BuildOffsets, Fsr4kOffsets, FrameRateOffsets, OffsetRegistry,
    ResolutionOffsets, ScriptHookOffsets, UiPromptOffsets, XBOX_SERIES_1_0_2_1,
};
pub use hook_abi::{HookError, HookExports, KeyboardHandlerFn, ScriptMainFn, VH_BLOCK_KEYBOARD, VH_BLOCK_PAD_NAV};
pub use scanner::{resolve_rip_rel32, scan_and_register, scan_mapped_module, Pattern, PatternError, PcPatternTable};
