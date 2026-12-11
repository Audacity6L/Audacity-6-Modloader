//! GTA VI `DECORATOR` native functions (16 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `DECORATOR::DECOR_EXIST_ON` — Native ID `0xCB9B2320262E3240` (`corroborated`).
///
/// - FiveM Lua alias: `DecorExistOn`
/// - C++ signature: `BOOL DECOR_EXIST_ON(Entity p0, int p1)`
#[doc(alias = "DECOR_EXIST_ON")]
#[doc(alias = "DecorExistOn")]
#[inline]
pub fn decor_exist_on(p0: Entity, p1: i32) -> bool {
    invoke(0xCB9B2320262E3240, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DECORATOR::DECOR_GET_BOOL` — Native ID `0x8E544E68210C0E4F` (`corroborated`).
///
/// - FiveM Lua alias: `DecorGetBool`
/// - C++ signature: `BOOL DECOR_GET_BOOL(Entity p0, int p1)`
#[doc(alias = "DECOR_GET_BOOL")]
#[doc(alias = "DecorGetBool")]
#[inline]
pub fn decor_get_bool(p0: Entity, p1: i32) -> bool {
    invoke(0x8E544E68210C0E4F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DECORATOR::DECOR_GET_INT` — Native ID `0x889D0264BB249D8D` (`corroborated`).
///
/// - FiveM Lua alias: `DecorGetInt`
/// - C++ signature: `int DECOR_GET_INT(Entity p0, int p1)`
#[doc(alias = "DECOR_GET_INT")]
#[doc(alias = "DecorGetInt")]
#[inline]
pub fn decor_get_int(p0: Entity, p1: i32) -> i32 {
    invoke(0x889D0264BB249D8D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DECORATOR::DECOR_IS_REGISTERED_AS_TYPE` — Native ID `0x3F960D8D8DCAAD87` (`corroborated`).
///
/// - FiveM Lua alias: `DecorIsRegisteredAsType`
/// - C++ signature: `BOOL DECOR_IS_REGISTERED_AS_TYPE(int p0, int p1)`
#[doc(alias = "DECOR_IS_REGISTERED_AS_TYPE")]
#[doc(alias = "DecorIsRegisteredAsType")]
#[inline]
pub fn decor_is_registered_as_type(p0: i32, p1: i32) -> bool {
    invoke(0x3F960D8D8DCAAD87, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DECORATOR::DECOR_REGISTER` — Native ID `0xB1C3C94CF4DAC29B` (`corroborated`).
///
/// - FiveM Lua alias: `DecorRegister`
/// - C++ signature: `void DECOR_REGISTER(int p0, int p1)`
#[doc(alias = "DECOR_REGISTER")]
#[doc(alias = "DecorRegister")]
#[inline]
pub fn decor_register(p0: i32, p1: i32) {
    invoke(0xB1C3C94CF4DAC29B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DECORATOR::DECOR_REGISTER_LOCK` — Native ID `0x973E4D2E393FF19E` (`inferred-medium`).
///
/// - FiveM Lua alias: `DecorRegisterLock`
/// - C++ signature: `void DECOR_REGISTER_LOCK()`
#[doc(alias = "DECOR_REGISTER_LOCK")]
#[doc(alias = "DecorRegisterLock")]
#[inline]
pub fn decor_register_lock() {
    invoke(0x973E4D2E393FF19E, |_| {})
}

/// `DECORATOR::DECOR_REMOVE` — Native ID `0x85F775E2D4580A78` (`corroborated`).
///
/// - FiveM Lua alias: `DecorRemove`
/// - C++ signature: `BOOL DECOR_REMOVE(Entity p0, int p1)`
#[doc(alias = "DECOR_REMOVE")]
#[doc(alias = "DecorRemove")]
#[inline]
pub fn decor_remove(p0: Entity, p1: i32) -> bool {
    invoke(0x85F775E2D4580A78, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DECORATOR::DECOR_SET_BOOL` — Native ID `0x64E3C88D01D91B9F` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `DecorSetBool`
/// - C++ signature: `BOOL DECOR_SET_BOOL(Entity p0, int p1, BOOL p2)`
#[doc(alias = "DECOR_SET_BOOL")]
#[doc(alias = "DecorSetBool")]
#[inline]
pub fn decor_set_bool(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0x64E3C88D01D91B9F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `DECORATOR::DECOR_SET_INT` — Native ID `0xAD59F6F01770B280` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `DecorSetInt`
/// - C++ signature: `BOOL DECOR_SET_INT(Entity p0, int p1, int p2)`
#[doc(alias = "DECOR_SET_INT")]
#[doc(alias = "DecorSetInt")]
#[inline]
pub fn decor_set_int(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0xAD59F6F01770B280, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `DECORATOR::DECOR_SET_STRING` — Native ID `0x00850203F98E3E5C` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `DecorSetString`
/// - C++ signature: `BOOL DECOR_SET_STRING(Entity p0, int p1, int p2)`
#[doc(alias = "DECOR_SET_STRING")]
#[doc(alias = "DecorSetString")]
#[inline]
pub fn decor_set_string(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x00850203F98E3E5C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `DECORATOR::DECOR_SET_TIME` — Native ID `0xD7B73299BFA908E6` (`inferred-medium`).
///
/// - FiveM Lua alias: `DecorSetTime`
/// - C++ signature: `BOOL DECOR_SET_TIME(Entity p0, int p1, int p2)`
#[doc(alias = "DECOR_SET_TIME")]
#[doc(alias = "DecorSetTime")]
#[inline]
pub fn decor_set_time(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0xD7B73299BFA908E6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `DECORATOR::_0x3B4DC664B99D2889` — Native ID `0x3B4DC664B99D2889` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3B4DC664B99D2889`
/// - C++ signature: `int _0x3B4DC664B99D2889(Entity p0, int p1)`
#[doc(alias = "_0x3B4DC664B99D2889")]
#[doc(alias = "N_0x3B4DC664B99D2889")]
#[inline]
pub fn _0x3b4dc664b99d2889(p0: Entity, p1: i32) -> i32 {
    invoke(0x3B4DC664B99D2889, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DECORATOR::_0x59921BFD86FE1993` — Native ID `0x59921BFD86FE1993` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x59921BFD86FE1993`
/// - C++ signature: `void _0x59921BFD86FE1993()`
#[doc(alias = "_0x59921BFD86FE1993")]
#[doc(alias = "N_0x59921BFD86FE1993")]
#[inline]
pub fn _0x59921bfd86fe1993() {
    invoke(0x59921BFD86FE1993, |_| {})
}

/// `DECORATOR::_0x6B9D823F6721FBB8` — Native ID `0x6B9D823F6721FBB8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6B9D823F6721FBB8`
/// - C++ signature: `Any _0x6B9D823F6721FBB8(Entity p0, int p1)`
#[doc(alias = "_0x6B9D823F6721FBB8")]
#[doc(alias = "N_0x6B9D823F6721FBB8")]
#[inline]
pub fn _0x6b9d823f6721fbb8(p0: Entity, p1: i32) -> Any {
    invoke(0x6B9D823F6721FBB8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DECORATOR::_0xB6D82EB7FC834996` — Native ID `0xB6D82EB7FC834996` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB6D82EB7FC834996`
/// - C++ signature: `void _0xB6D82EB7FC834996()`
#[doc(alias = "_0xB6D82EB7FC834996")]
#[doc(alias = "N_0xB6D82EB7FC834996")]
#[inline]
pub fn _0xb6d82eb7fc834996() {
    invoke(0xB6D82EB7FC834996, |_| {})
}

/// `DECORATOR::_DECOR_REGISTER_NETWORKED` — Native ID `0x7748093DBA78C8B0` (`guide`).
///
/// - FiveM Lua alias: `_DecorRegisterNetworked`
/// - C++ signature: `void _DECOR_REGISTER_NETWORKED(int p0, int p1, BOOL p2)`
#[doc(alias = "_DECOR_REGISTER_NETWORKED")]
#[doc(alias = "_DecorRegisterNetworked")]
#[inline]
pub fn _decor_register_networked(p0: i32, p1: i32, p2: bool) {
    invoke(0x7748093DBA78C8B0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
