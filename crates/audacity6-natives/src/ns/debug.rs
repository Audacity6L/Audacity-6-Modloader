//! GTA VI `DEBUG` native functions (7 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `DEBUG::PRINTBOOL` — Native ID `0x62632AEC5980F4FC` (`verified-medium`).
///
/// - FiveM Lua alias: `Printbool`
/// - C++ signature: `void PRINTBOOL(BOOL p0)`
#[doc(alias = "PRINTBOOL")]
#[doc(alias = "Printbool")]
#[inline]
pub fn printbool(p0: bool) {
    invoke(0x62632AEC5980F4FC, |args| {
        push_arg(args, &p0);
    })
}

/// `DEBUG::PRINTFLOAT` — Native ID `0x9610EA9C780FFA36` (`verified-medium`).
///
/// - FiveM Lua alias: `Printfloat`
/// - C++ signature: `void PRINTFLOAT(float p0)`
#[doc(alias = "PRINTFLOAT")]
#[doc(alias = "Printfloat")]
#[inline]
pub fn printfloat(p0: f32) {
    invoke(0x9610EA9C780FFA36, |args| {
        push_arg(args, &p0);
    })
}

/// `DEBUG::PRINTINT` — Native ID `0xCF25848518D1DCB4` (`verified-medium`).
///
/// - FiveM Lua alias: `Printint`
/// - C++ signature: `void PRINTINT(int p0)`
#[doc(alias = "PRINTINT")]
#[doc(alias = "Printint")]
#[inline]
pub fn printint(p0: i32) {
    invoke(0xCF25848518D1DCB4, |args| {
        push_arg(args, &p0);
    })
}

/// `DEBUG::PRINTSTRING` — Native ID `0x5B0F1F5A271C2DD5` (`verified-medium`).
///
/// - FiveM Lua alias: `Printstring`
/// - C++ signature: `void PRINTSTRING(Any p0)`
#[doc(alias = "PRINTSTRING")]
#[doc(alias = "Printstring")]
#[inline]
pub fn printstring(p0: Any) {
    invoke(0x5B0F1F5A271C2DD5, |args| {
        push_arg(args, &p0);
    })
}

/// `DEBUG::PRINTVECTOR` — Native ID `0xBF463411DC335470` (`verified-medium`).
///
/// - FiveM Lua alias: `Printvector`
/// - C++ signature: `void PRINTVECTOR(Vector3 p0)`
#[doc(alias = "PRINTVECTOR")]
#[doc(alias = "Printvector")]
#[inline]
pub fn printvector(p0: Vector3) {
    invoke(0xBF463411DC335470, |args| {
        push_arg(args, &p0);
    })
}

/// `DEBUG::VI_CRASH_NOW_INT` — Native ID `0x8FF02DDB3D89C6BE` (`verified-deny`).
///
/// - FiveM Lua alias: `ViCrashNowInt`
/// - C++ signature: `void VI_CRASH_NOW_INT(int p0)`
#[doc(alias = "VI_CRASH_NOW_INT")]
#[doc(alias = "ViCrashNowInt")]
#[inline]
pub fn vi_crash_now_int(p0: i32) {
    invoke(0x8FF02DDB3D89C6BE, |args| {
        push_arg(args, &p0);
    })
}

/// `DEBUG::VI_CRASH_NOW_STRING` — Native ID `0x2F379AA0F02C1306` (`verified-deny`).
///
/// - FiveM Lua alias: `ViCrashNowString`
/// - C++ signature: `void VI_CRASH_NOW_STRING(Any p0)`
#[doc(alias = "VI_CRASH_NOW_STRING")]
#[doc(alias = "ViCrashNowString")]
#[inline]
pub fn vi_crash_now_string(p0: Any) {
    invoke(0x2F379AA0F02C1306, |args| {
        push_arg(args, &p0);
    })
}
