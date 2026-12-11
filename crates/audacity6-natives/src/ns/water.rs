//! GTA VI `WATER` native functions (4 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `WATER::GET_WATER_HEIGHT` — Native ID `0xD77EC09603574DC0` (`corroborated`).
///
/// - FiveM Lua alias: `GetWaterHeight`
/// - C++ signature: `BOOL GET_WATER_HEIGHT(Vector3 p0, Any p1)`
#[doc(alias = "GET_WATER_HEIGHT")]
#[doc(alias = "GetWaterHeight")]
#[inline]
pub fn get_water_height(p0: Vector3, p1: Any) -> bool {
    invoke(0xD77EC09603574DC0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WATER::GET_WATER_HEIGHT_NO_WAVES` — Native ID `0x5D9D3FC0230C96F5` (`corroborated`).
///
/// - FiveM Lua alias: `GetWaterHeightNoWaves`
/// - C++ signature: `BOOL GET_WATER_HEIGHT_NO_WAVES(Vector3 p0, Any p1)`
#[doc(alias = "GET_WATER_HEIGHT_NO_WAVES")]
#[doc(alias = "GetWaterHeightNoWaves")]
#[inline]
pub fn get_water_height_no_waves(p0: Vector3, p1: Any) -> bool {
    invoke(0x5D9D3FC0230C96F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WATER::SET_CALMED_WAVE_HEIGHT_SCALER` — Native ID `0x72311B09CC69CACF` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetCalmedWaveHeightScaler`
/// - C++ signature: `void SET_CALMED_WAVE_HEIGHT_SCALER(float p0)`
#[doc(alias = "SET_CALMED_WAVE_HEIGHT_SCALER")]
#[doc(alias = "SetCalmedWaveHeightScaler")]
#[inline]
pub fn set_calmed_wave_height_scaler(p0: f32) {
    invoke(0x72311B09CC69CACF, |args| {
        push_arg(args, &p0);
    })
}

/// `WATER::TEST_VERTICAL_PROBE_AGAINST_ALL_WATER` — Native ID `0xE1CEBD1DD4CBAE05` (`corroborated`).
///
/// - FiveM Lua alias: `TestVerticalProbeAgainstAllWater`
/// - C++ signature: `Hash TEST_VERTICAL_PROBE_AGAINST_ALL_WATER(Vector3 p0, int p1, Any p2)`
#[doc(alias = "TEST_VERTICAL_PROBE_AGAINST_ALL_WATER")]
#[doc(alias = "TestVerticalProbeAgainstAllWater")]
#[inline]
pub fn test_vertical_probe_against_all_water(p0: Vector3, p1: i32, p2: Any) -> Hash {
    invoke(0xE1CEBD1DD4CBAE05, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
