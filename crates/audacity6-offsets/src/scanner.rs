//! Byte-pattern (AOB) & RIP-relative x64 scanner for build-independent GTA VI PC hooking.
//!
//! Instead of relying on hardcoded RVAs across patches, PC hooks define IDA-style
//! signatures (e.g. `"48 8B 05 ? ? ? ? 48 85 C0 74 ?"`) and resolve `rip + rel32`
//! pointers dynamically at startup into [`OffsetRegistry`].

use thiserror::Error;

use crate::builds::{
    BuildFingerprint, BuildOffsets, Fsr4kOffsets, FrameRateOffsets, OffsetRegistry,
    ResolutionOffsets, ScriptHookOffsets, UiPromptOffsets,
};

/// Errors produced when parsing or scanning an AOB signature.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PatternError {
    #[error("pattern is empty")]
    Empty,
    #[error("invalid hex byte `{0}`")]
    InvalidByte(String),
}

/// Parsed IDA-style byte pattern (`Some(byte)` = exact match, `None` = wildcard `?` / `??`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub bytes: Vec<Option<u8>>,
}

impl Pattern {
    /// Parses an IDA-style signature like `"48 89 5C 24 ? 57 48 83 EC 20"`.
    pub fn parse(spec: &str) -> Result<Self, PatternError> {
        let mut bytes = Vec::new();
        for tok in spec.split_whitespace() {
            if tok == "?" || tok == "??" {
                bytes.push(None);
            } else if tok.len() == 2 {
                let b = u8::from_str_radix(tok, 16)
                    .map_err(|_| PatternError::InvalidByte(tok.to_owned()))?;
                bytes.push(Some(b));
            } else {
                return Err(PatternError::InvalidByte(tok.to_owned()));
            }
        }
        if bytes.is_empty() {
            return Err(PatternError::Empty);
        }
        Ok(Self { bytes })
    }

    /// Creates a pattern from an exact slice of bytes (useful for known instruction sequences).
    pub fn exact(slice: &[u8]) -> Self {
        Self {
            bytes: slice.iter().copied().map(Some).collect(),
        }
    }

    /// Finds the first matching offset inside `haystack`.
    pub fn find_first(&self, haystack: &[u8]) -> Option<usize> {
        let pat_len = self.bytes.len();
        if pat_len == 0 || haystack.len() < pat_len {
            return None;
        }
        let first_fixed = self.bytes.iter().position(|b| b.is_some());
        match first_fixed {
            Some(anchor_idx) => {
                let anchor_byte = self.bytes[anchor_idx].expect("checked is_some");
                let mut pos = anchor_idx;
                let end = haystack.len() - (pat_len - anchor_idx);
                while pos <= end {
                    let rel = haystack[pos..=end].iter().position(|&b| b == anchor_byte)?;
                    let start = pos + rel - anchor_idx;
                    if self.matches_at(&haystack[start..start + pat_len]) {
                        return Some(start);
                    }
                    pos = pos + rel + 1;
                }
                None
            }
            None => Some(0),
        }
    }

    /// Finds all matching offsets inside `haystack`.
    pub fn find_all(&self, haystack: &[u8]) -> Vec<usize> {
        let mut out = Vec::new();
        let mut cursor = 0;
        while cursor < haystack.len() {
            let Some(rel) = self.find_first(&haystack[cursor..]) else {
                break;
            };
            let abs = cursor + rel;
            out.push(abs);
            cursor = abs + 1;
        }
        out
    }

    #[inline]
    fn matches_at(&self, window: &[u8]) -> bool {
        self.bytes
            .iter()
            .zip(window.iter())
            .all(|(p, &b)| p.is_none_or(|expected| expected == b))
    }
}

/// Resolves an x86-64 RIP-relative `rel32` displacement inside `image_bytes`.
///
/// Example: `48 8B 05 [disp32]` at `match_offset` -> `insn_len = 7`, `disp_offset = 3`.
pub fn resolve_rip_rel32(
    image_bytes: &[u8],
    match_offset: usize,
    disp_offset: usize,
    insn_len: usize,
) -> Option<usize> {
    let disp_pos = match_offset.checked_add(disp_offset)?;
    let slice = image_bytes.get(disp_pos..disp_pos + 4)?;
    let disp = i32::from_le_bytes(slice.try_into().ok()?);
    let next_ip = match_offset.checked_add(insn_len)? as isize;
    usize::try_from(next_ip.checked_add(disp as isize)?).ok()
}

/// Scans a live mapped Windows module (`base..base+size`) for an IDA pattern.
///
/// # Safety
/// `base..base+size` must be readable virtual memory inside the current process.
pub unsafe fn scan_mapped_module(base: usize, size: usize, spec: &str) -> Result<Option<usize>, PatternError> {
    let pat = Pattern::parse(spec)?;
    if base == 0 || size == 0 {
        return Ok(None);
    }
    let slice = unsafe { std::slice::from_raw_parts(base as *const u8, size) };
    Ok(pat.find_first(slice).map(|rva| base + rva))
}

/// Signature bundle used to auto-discover offsets on a new GTA VI PC build.
#[derive(Clone, Debug, Default)]
pub struct PcPatternTable {
    pub player_ped_id_tick: Option<String>,
    pub movie_address_builder: Option<String>,
    pub string_assign: Option<String>,
    pub set_screen_size: Option<String>,
    pub upscaler_picker: Option<String>,
    pub frame_us_load: Option<String>,
}

/// Scans an in-memory or disk game image with `patterns` and registers the
/// discovered [`BuildOffsets`] into [`OffsetRegistry::global`].
pub fn scan_and_register(
    fingerprint: BuildFingerprint,
    image_bytes: &[u8],
    patterns: &PcPatternTable,
) -> Result<BuildOffsets, PatternError> {
    let find_opt = |spec: &Option<String>| -> Result<usize, PatternError> {
        let Some(s) = spec.as_deref() else {
            return Ok(0);
        };
        let pat = Pattern::parse(s)?;
        Ok(pat.find_first(image_bytes).unwrap_or(0))
    };

    let movie_site = find_opt(&patterns.movie_address_builder)?;
    let movie_ptr = if movie_site != 0 {
        resolve_rip_rel32(image_bytes, movie_site, 3, 7).unwrap_or(movie_site)
    } else {
        0
    };

    let offsets = BuildOffsets {
        fingerprint,
        script_hook: ScriptHookOffsets {
            player_ped_id_tick: find_opt(&patterns.player_ped_id_tick)?,
        },
        ui_prompts: UiPromptOffsets {
            movie_address_builder: movie_ptr,
            string_assign: find_opt(&patterns.string_assign)?,
        },
        frame_rate: FrameRateOffsets {
            frame_us: 0,
            limiter_on: 0,
            timers: [0; 7],
            interval_table: 0,
            settings_apply_fns: [0; 2],
            frame_limiter_fn: 0,
            script_fps_fn: 0,
            sim_timer_query_fn: 0,
            sim_step_fn: 0,
            sim_min_step_addr: 0,
            sim_rate_fn: 0,
            load_sites: [find_opt(&patterns.frame_us_load)?, 0],
            sim_rate_site: 0,
        },
        resolution: ResolutionOffsets {
            set_screen_size_fn: find_opt(&patterns.set_screen_size)?,
            screen_width_addr: 0,
            screen_height_addr: 0,
            height_changed_fn: 0,
            output_patch_site: 0,
            pool_check_site: 0,
            display_mode_table: 0,
            upscaler_picker_fn: find_opt(&patterns.upscaler_picker)?,
            own_upscaler_scale_site: 0,
            ffx_scale_fn: 0,
            supported_modes: [
                (1280, 720),
                (1664, 936),
                (1920, 1080),
                (2560, 1440),
                (3840, 2160),
            ],
        },
        fsr_4k: Fsr4kOffsets {
            sdr_mode_addr: 0,
            fsr_scene_scale_addr: 0,
            picker_at: 0,
            render_size_branch: 0,
            native_load: 0,
            quality_load: 0,
        },
    };

    OffsetRegistry::global().register(offsets);
    Ok(offsets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_matches_with_wildcards_and_rip_rel32() {
        // Fake image bytes at offset 4: mov rax, [rip + 0x10] (48 8B 05 10 00 00 00) -> next IP = 11 -> target = 0x1B (27)
        let image = [
            0x90, 0x90, 0xCC, 0xCC,
            0x48, 0x8B, 0x05, 0x10, 0x00, 0x00, 0x00,
            0x48, 0x85, 0xC0,
        ];
        let pat = Pattern::parse("48 8B 05 ? ? ?? ? 48 85 C0").unwrap();
        let pos = pat.find_first(&image).expect("pattern should match");
        assert_eq!(pos, 4);
        assert_eq!(resolve_rip_rel32(&image, pos, 3, 7), Some(27));
    }

    #[test]
    fn scan_and_register_populates_new_pc_build() {
        let image = [
            0x00, 0x00,
            0x48, 0x83, 0xEC, 0x28, 0xB8, 0x06, 0x00, 0x00, 0x00, 0xC3,
        ];
        let fp = BuildFingerprint {
            label: "PC 1.0.0 Test",
            platform: "win64",
            pe_timestamp: 2000000001,
            blake3: "pc_test_hash",
        };
        let table = PcPatternTable {
            upscaler_picker: Some("48 83 EC 28 B8 ? 00 00 00 C3".into()),
            ..Default::default()
        };
        let off = scan_and_register(fp, &image, &table).unwrap();
        assert_eq!(off.resolution.upscaler_picker_fn, 2);
        assert!(OffsetRegistry::global().by_version(2000000001).is_some());
    }
}
