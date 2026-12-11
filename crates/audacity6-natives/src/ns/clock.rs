//! GTA VI `CLOCK` native functions (19 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `CLOCK::ADD_TO_CLOCK_TIME` — Native ID `0x88FE2CC95483DAE3` (`corroborated`).
///
/// - FiveM Lua alias: `AddToClockTime`
/// - C++ signature: `void ADD_TO_CLOCK_TIME(int p0, int p1, int p2)`
#[doc(alias = "ADD_TO_CLOCK_TIME")]
#[doc(alias = "AddToClockTime")]
#[inline]
pub fn add_to_clock_time(p0: i32, p1: i32, p2: i32) {
    invoke(0x88FE2CC95483DAE3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CLOCK::ADVANCE_CLOCK_TIME_TO` — Native ID `0x1772F4E2FE7B8AF5` (`corroborated`).
///
/// - FiveM Lua alias: `AdvanceClockTimeTo`
/// - C++ signature: `void ADVANCE_CLOCK_TIME_TO(int p0, int p1, int p2)`
#[doc(alias = "ADVANCE_CLOCK_TIME_TO")]
#[doc(alias = "AdvanceClockTimeTo")]
#[inline]
pub fn advance_clock_time_to(p0: i32, p1: i32, p2: i32) {
    invoke(0x1772F4E2FE7B8AF5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CLOCK::GET_CLOCK_DAY_OF_MONTH` — Native ID `0x3ABB7F5A20D02869` (`verified-high`).
///
/// - FiveM Lua alias: `GetClockDayOfMonth`
/// - C++ signature: `int GET_CLOCK_DAY_OF_MONTH()`
#[doc(alias = "GET_CLOCK_DAY_OF_MONTH")]
#[doc(alias = "GetClockDayOfMonth")]
#[inline]
pub fn get_clock_day_of_month() -> i32 {
    invoke(0x3ABB7F5A20D02869, |_| {})
}

/// `CLOCK::GET_CLOCK_DAY_OF_WEEK` — Native ID `0x804CFF89B22FD2B3` (`verified-medium`).
///
/// - FiveM Lua alias: `GetClockDayOfWeek`
/// - C++ signature: `int GET_CLOCK_DAY_OF_WEEK()`
#[doc(alias = "GET_CLOCK_DAY_OF_WEEK")]
#[doc(alias = "GetClockDayOfWeek")]
#[inline]
pub fn get_clock_day_of_week() -> i32 {
    invoke(0x804CFF89B22FD2B3, |_| {})
}

/// `CLOCK::GET_CLOCK_HOURS` — Native ID `0x3D4E6E6637D30DF7` (`verified-high`).
///
/// - FiveM Lua alias: `GetClockHours`
/// - C++ signature: `int GET_CLOCK_HOURS()`
#[doc(alias = "GET_CLOCK_HOURS")]
#[doc(alias = "GetClockHours")]
#[inline]
pub fn get_clock_hours() -> i32 {
    invoke(0x3D4E6E6637D30DF7, |_| {})
}

/// `CLOCK::GET_CLOCK_MINUTES` — Native ID `0x47DC2440B1E9DDCE` (`verified-high`).
///
/// - FiveM Lua alias: `GetClockMinutes`
/// - C++ signature: `int GET_CLOCK_MINUTES()`
#[doc(alias = "GET_CLOCK_MINUTES")]
#[doc(alias = "GetClockMinutes")]
#[inline]
pub fn get_clock_minutes() -> i32 {
    invoke(0x47DC2440B1E9DDCE, |_| {})
}

/// `CLOCK::GET_CLOCK_MONTH` — Native ID `0x86154E53D2BB1703` (`verified-high`).
///
/// - FiveM Lua alias: `GetClockMonth`
/// - C++ signature: `int GET_CLOCK_MONTH()`
#[doc(alias = "GET_CLOCK_MONTH")]
#[doc(alias = "GetClockMonth")]
#[inline]
pub fn get_clock_month() -> i32 {
    invoke(0x86154E53D2BB1703, |_| {})
}

/// `CLOCK::GET_CLOCK_SECONDS` — Native ID `0x9D4A0F7F49EFE541` (`verified-high`).
///
/// - FiveM Lua alias: `GetClockSeconds`
/// - C++ signature: `int GET_CLOCK_SECONDS()`
#[doc(alias = "GET_CLOCK_SECONDS")]
#[doc(alias = "GetClockSeconds")]
#[inline]
pub fn get_clock_seconds() -> i32 {
    invoke(0x9D4A0F7F49EFE541, |_| {})
}

/// `CLOCK::GET_CLOCK_YEAR` — Native ID `0x73B5B7451EC9235D` (`verified-high`).
///
/// - FiveM Lua alias: `GetClockYear`
/// - C++ signature: `int GET_CLOCK_YEAR()`
#[doc(alias = "GET_CLOCK_YEAR")]
#[doc(alias = "GetClockYear")]
#[inline]
pub fn get_clock_year() -> i32 {
    invoke(0x73B5B7451EC9235D, |_| {})
}

/// `CLOCK::GET_MILLISECONDS_PER_GAME_MINUTE` — Native ID `0x9AFE13AD1B3472ED` (`corroborated`).
///
/// - FiveM Lua alias: `GetMillisecondsPerGameMinute`
/// - C++ signature: `int GET_MILLISECONDS_PER_GAME_MINUTE()`
#[doc(alias = "GET_MILLISECONDS_PER_GAME_MINUTE")]
#[doc(alias = "GetMillisecondsPerGameMinute")]
#[inline]
pub fn get_milliseconds_per_game_minute() -> i32 {
    invoke(0x9AFE13AD1B3472ED, |_| {})
}

/// `CLOCK::GET_POSIX_TIME` — Native ID `0x587B1BAA6FCC752B` (`corroborated`).
///
/// - FiveM Lua alias: `GetPosixTime`
/// - C++ signature: `void GET_POSIX_TIME(Any p0, Any p1, Any p2, Any p3, Entity p4)`
#[doc(alias = "GET_POSIX_TIME")]
#[doc(alias = "GetPosixTime")]
#[inline]
pub fn get_posix_time(p0: Any, p1: Any, p2: Any, p3: Any, p4: Entity) {
    invoke(0x587B1BAA6FCC752B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `CLOCK::PAUSE_CLOCK` — Native ID `0x6D40C881B2E5A6F3` (`corroborated`).
///
/// - FiveM Lua alias: `PauseClock`
/// - C++ signature: `void PAUSE_CLOCK(BOOL p0, BOOL p1)`
#[doc(alias = "PAUSE_CLOCK")]
#[doc(alias = "PauseClock")]
#[inline]
pub fn pause_clock(p0: bool, p1: bool) {
    invoke(0x6D40C881B2E5A6F3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CLOCK::SET_CLOCK_DATE` — Native ID `0xA9D6BE1DFD52CF6D` (`corroborated`).
///
/// - FiveM Lua alias: `SetClockDate`
/// - C++ signature: `void SET_CLOCK_DATE(int p0, int p1, int p2)`
#[doc(alias = "SET_CLOCK_DATE")]
#[doc(alias = "SetClockDate")]
#[inline]
pub fn set_clock_date(p0: i32, p1: i32, p2: i32) {
    invoke(0xA9D6BE1DFD52CF6D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CLOCK::SET_CLOCK_TIME` — Native ID `0x04D21127C5AD3A60` (`verified-high`).
///
/// - FiveM Lua alias: `SetClockTime`
/// - C++ signature: `void SET_CLOCK_TIME(int p0, int p1, int p2, BOOL p3)`
#[doc(alias = "SET_CLOCK_TIME")]
#[doc(alias = "SetClockTime")]
#[inline]
pub fn set_clock_time(p0: i32, p1: i32, p2: i32, p3: bool) {
    invoke(0x04D21127C5AD3A60, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CLOCK::VI_GET_CLOCK_EPOCH_SECONDS` — Native ID `0xED1BC94D87027417` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetClockEpochSeconds`
/// - C++ signature: `int VI_GET_CLOCK_EPOCH_SECONDS()`
#[doc(alias = "VI_GET_CLOCK_EPOCH_SECONDS")]
#[doc(alias = "ViGetClockEpochSeconds")]
#[inline]
pub fn vi_get_clock_epoch_seconds() -> i32 {
    invoke(0xED1BC94D87027417, |_| {})
}

/// `CLOCK::_0x61BC3587F75FBDFC` — Native ID `0x61BC3587F75FBDFC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x61BC3587F75FBDFC`
/// - C++ signature: `void _0x61BC3587F75FBDFC(int p0, int p1)`
#[doc(alias = "_0x61BC3587F75FBDFC")]
#[doc(alias = "N_0x61BC3587F75FBDFC")]
#[inline]
pub fn _0x61bc3587f75fbdfc(p0: i32, p1: i32) {
    invoke(0x61BC3587F75FBDFC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CLOCK::_0x78887E27C51AC622` — Native ID `0x78887E27C51AC622` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x78887E27C51AC622`
/// - C++ signature: `void _0x78887E27C51AC622(Any p0, int p1, int p2, int p3, int p4, int p5, int p6)`
#[doc(alias = "_0x78887E27C51AC622")]
#[doc(alias = "N_0x78887E27C51AC622")]
#[inline]
pub fn _0x78887e27c51ac622(p0: Any, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32) {
    invoke(0x78887E27C51AC622, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `CLOCK::_0xB8D92EFD5703A770` — Native ID `0xB8D92EFD5703A770` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB8D92EFD5703A770`
/// - C++ signature: `void _0xB8D92EFD5703A770(float p0, BOOL p1)`
#[doc(alias = "_0xB8D92EFD5703A770")]
#[doc(alias = "N_0xB8D92EFD5703A770")]
#[inline]
pub fn _0xb8d92efd5703a770(p0: f32, p1: bool) {
    invoke(0xB8D92EFD5703A770, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CLOCK::_SET_MILLISECONDS_PER_GAME_MINUTE` — Native ID `0xB7253097FB1124C7` (`guide`).
///
/// - FiveM Lua alias: `_SetMillisecondsPerGameMinute`
/// - C++ signature: `void _SET_MILLISECONDS_PER_GAME_MINUTE(int p0)`
#[doc(alias = "_SET_MILLISECONDS_PER_GAME_MINUTE")]
#[doc(alias = "_SetMillisecondsPerGameMinute")]
#[inline]
pub fn _set_milliseconds_per_game_minute(p0: i32) {
    invoke(0xB7253097FB1124C7, |args| {
        push_arg(args, &p0);
    })
}
