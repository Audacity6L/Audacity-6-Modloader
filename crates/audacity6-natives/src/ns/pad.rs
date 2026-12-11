//! GTA VI `PAD` native functions (16 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `PAD::DISABLE_CONTROL_ACTION` — Native ID `0xF863094301664992` (`verified-high`).
///
/// - FiveM Lua alias: `DisableControlAction`
/// - C++ signature: `void DISABLE_CONTROL_ACTION(int p0, Hash p1, BOOL p2)`
#[doc(alias = "DISABLE_CONTROL_ACTION")]
#[doc(alias = "DisableControlAction")]
#[inline]
pub fn disable_control_action(p0: i32, p1: Hash, p2: bool) {
    invoke(0xF863094301664992, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PAD::ENABLE_CONTROL_ACTION` — Native ID `0xA29B3EAACAEDDFDA` (`verified-high`).
///
/// - FiveM Lua alias: `EnableControlAction`
/// - C++ signature: `void ENABLE_CONTROL_ACTION(int p0, Hash p1, BOOL p2)`
#[doc(alias = "ENABLE_CONTROL_ACTION")]
#[doc(alias = "EnableControlAction")]
#[inline]
pub fn enable_control_action(p0: i32, p1: Hash, p2: bool) {
    invoke(0xA29B3EAACAEDDFDA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PAD::GET_CONTROL_HOW_LONG_AGO` — Native ID `0x6D512745282DD0AA` (`corroborated`).
///
/// - FiveM Lua alias: `GetControlHowLongAgo`
/// - C++ signature: `int GET_CONTROL_HOW_LONG_AGO(int p0)`
#[doc(alias = "GET_CONTROL_HOW_LONG_AGO")]
#[doc(alias = "GetControlHowLongAgo")]
#[inline]
pub fn get_control_how_long_ago(p0: i32) -> i32 {
    invoke(0x6D512745282DD0AA, |args| {
        push_arg(args, &p0);
    })
}

/// `PAD::GET_CONTROL_NORMAL` — Native ID `0xACD84A9C13C36472` (`corroborated`).
///
/// - FiveM Lua alias: `GetControlNormal`
/// - C++ signature: `float GET_CONTROL_NORMAL(int p0, Hash p1)`
#[doc(alias = "GET_CONTROL_NORMAL")]
#[doc(alias = "GetControlNormal")]
#[inline]
pub fn get_control_normal(p0: i32, p1: Hash) -> f32 {
    invoke(0xACD84A9C13C36472, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PAD::GET_CONTROL_UNBOUND_NORMAL` — Native ID `0x13ADF63AA47B2F63` (`corroborated`).
///
/// - FiveM Lua alias: `GetControlUnboundNormal`
/// - C++ signature: `float GET_CONTROL_UNBOUND_NORMAL(int p0, Hash p1)`
#[doc(alias = "GET_CONTROL_UNBOUND_NORMAL")]
#[doc(alias = "GetControlUnboundNormal")]
#[inline]
pub fn get_control_unbound_normal(p0: i32, p1: Hash) -> f32 {
    invoke(0x13ADF63AA47B2F63, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PAD::GET_CONTROL_VALUE` — Native ID `0x9792D3D826A18617` (`corroborated`).
///
/// - FiveM Lua alias: `GetControlValue`
/// - C++ signature: `Hash GET_CONTROL_VALUE(int p0, Hash p1)`
#[doc(alias = "GET_CONTROL_VALUE")]
#[doc(alias = "GetControlValue")]
#[inline]
pub fn get_control_value(p0: i32, p1: Hash) -> Hash {
    invoke(0x9792D3D826A18617, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PAD::IS_CONTROL_JUST_PRESSED` — Native ID `0xE224B6D0A7FBE8EF` (`verified-high`).
///
/// - FiveM Lua alias: `IsControlJustPressed`
/// - C++ signature: `BOOL IS_CONTROL_JUST_PRESSED(int p0, Hash p1)`
#[doc(alias = "IS_CONTROL_JUST_PRESSED")]
#[doc(alias = "IsControlJustPressed")]
#[inline]
pub fn is_control_just_pressed(p0: i32, p1: Hash) -> bool {
    invoke(0xE224B6D0A7FBE8EF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PAD::IS_CONTROL_JUST_RELEASED` — Native ID `0x62C7BE19AF06BFDA` (`corroborated`).
///
/// - FiveM Lua alias: `IsControlJustReleased`
/// - C++ signature: `BOOL IS_CONTROL_JUST_RELEASED(int p0, Hash p1)`
#[doc(alias = "IS_CONTROL_JUST_RELEASED")]
#[doc(alias = "IsControlJustReleased")]
#[inline]
pub fn is_control_just_released(p0: i32, p1: Hash) -> bool {
    invoke(0x62C7BE19AF06BFDA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PAD::IS_CONTROL_PRESSED` — Native ID `0x6A8DA5B50C5DE432` (`verified-high`).
///
/// - FiveM Lua alias: `IsControlPressed`
/// - C++ signature: `BOOL IS_CONTROL_PRESSED(int p0, Hash p1)`
#[doc(alias = "IS_CONTROL_PRESSED")]
#[doc(alias = "IsControlPressed")]
#[inline]
pub fn is_control_pressed(p0: i32, p1: Hash) -> bool {
    invoke(0x6A8DA5B50C5DE432, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PAD::IS_CONTROL_RELEASED` — Native ID `0x0C7788229B711C18` (`corroborated`).
///
/// - FiveM Lua alias: `IsControlReleased`
/// - C++ signature: `BOOL IS_CONTROL_RELEASED(int p0, Hash p1)`
#[doc(alias = "IS_CONTROL_RELEASED")]
#[doc(alias = "IsControlReleased")]
#[inline]
pub fn is_control_released(p0: i32, p1: Hash) -> bool {
    invoke(0x0C7788229B711C18, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PAD::IS_LOOK_INVERTED` — Native ID `0xED7FFEF28849EDAC` (`corroborated`).
///
/// - FiveM Lua alias: `IsLookInverted`
/// - C++ signature: `BOOL IS_LOOK_INVERTED()`
#[doc(alias = "IS_LOOK_INVERTED")]
#[doc(alias = "IsLookInverted")]
#[inline]
pub fn is_look_inverted() -> bool {
    invoke(0xED7FFEF28849EDAC, |_| {})
}

/// `PAD::IS_USING_KEYBOARD_AND_MOUSE` — Native ID `0xD81D48E75A8E2B98` (`corroborated`).
///
/// - FiveM Lua alias: `IsUsingKeyboardAndMouse`
/// - C++ signature: `int IS_USING_KEYBOARD_AND_MOUSE(int p0)`
#[doc(alias = "IS_USING_KEYBOARD_AND_MOUSE")]
#[doc(alias = "IsUsingKeyboardAndMouse")]
#[inline]
pub fn is_using_keyboard_and_mouse(p0: i32) -> i32 {
    invoke(0xD81D48E75A8E2B98, |args| {
        push_arg(args, &p0);
    })
}

/// `PAD::SET_CONTROL_SHAKE` — Native ID `0xECA72F2AB74C7793` (`corroborated`).
///
/// - FiveM Lua alias: `SetControlShake`
/// - C++ signature: `void SET_CONTROL_SHAKE(int p0, int p1, int p2)`
#[doc(alias = "SET_CONTROL_SHAKE")]
#[doc(alias = "SetControlShake")]
#[inline]
pub fn set_control_shake(p0: i32, p1: i32, p2: i32) {
    invoke(0xECA72F2AB74C7793, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PAD::SET_CONTROL_VALUE_NEXT_FRAME` — Native ID `0x045C4FA1175DA798` (`corroborated`).
///
/// - FiveM Lua alias: `SetControlValueNextFrame`
/// - C++ signature: `BOOL SET_CONTROL_VALUE_NEXT_FRAME(int p0, Hash p1, float p2)`
#[doc(alias = "SET_CONTROL_VALUE_NEXT_FRAME")]
#[doc(alias = "SetControlValueNextFrame")]
#[inline]
pub fn set_control_value_next_frame(p0: i32, p1: Hash, p2: f32) -> bool {
    invoke(0x045C4FA1175DA798, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PAD::SET_INPUT_EXCLUSIVE` — Native ID `0x11D6124E121B891A` (`corroborated`).
///
/// - FiveM Lua alias: `SetInputExclusive`
/// - C++ signature: `void SET_INPUT_EXCLUSIVE(int p0, Hash p1)`
#[doc(alias = "SET_INPUT_EXCLUSIVE")]
#[doc(alias = "SetInputExclusive")]
#[inline]
pub fn set_input_exclusive(p0: i32, p1: Hash) {
    invoke(0x11D6124E121B891A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PAD::STOP_CONTROL_SHAKE` — Native ID `0xA1732372C73E95CF` (`corroborated`).
///
/// - FiveM Lua alias: `StopControlShake`
/// - C++ signature: `void STOP_CONTROL_SHAKE(int p0)`
#[doc(alias = "STOP_CONTROL_SHAKE")]
#[doc(alias = "StopControlShake")]
#[inline]
pub fn stop_control_shake(p0: i32) {
    invoke(0xA1732372C73E95CF, |args| {
        push_arg(args, &p0);
    })
}
