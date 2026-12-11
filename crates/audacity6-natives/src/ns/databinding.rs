//! GTA VI `DATABINDING` native functions (10 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `DATABINDING::DATABINDING_READ_INT` — Native ID `0x7DA68AEDA8F87B28` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `DatabindingReadInt`
/// - C++ signature: `int DATABINDING_READ_INT(int p0)`
#[doc(alias = "DATABINDING_READ_INT")]
#[doc(alias = "DatabindingReadInt")]
#[inline]
pub fn databinding_read_int(p0: i32) -> i32 {
    invoke(0x7DA68AEDA8F87B28, |args| {
        push_arg(args, &p0);
    })
}

/// `DATABINDING::_DATABINDING_ADD_DATA_BOOL_BY_HASH` — Native ID `0xD1358F29436A2C51` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingAddDataBoolByHash`
/// - C++ signature: `Hash _DATABINDING_ADD_DATA_BOOL_BY_HASH(int p0, Hash p1, BOOL p2)`
#[doc(alias = "_DATABINDING_ADD_DATA_BOOL_BY_HASH")]
#[doc(alias = "_DatabindingAddDataBoolByHash")]
#[inline]
pub fn _databinding_add_data_bool_by_hash(p0: i32, p1: Hash, p2: bool) -> Hash {
    invoke(0xD1358F29436A2C51, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `DATABINDING::_DATABINDING_ADD_DATA_CONTAINER_BY_HASH` — Native ID `0xA4497DA86744EBCB` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingAddDataContainerByHash`
/// - C++ signature: `Hash _DATABINDING_ADD_DATA_CONTAINER_BY_HASH(int p0, Hash p1)`
#[doc(alias = "_DATABINDING_ADD_DATA_CONTAINER_BY_HASH")]
#[doc(alias = "_DatabindingAddDataContainerByHash")]
#[inline]
pub fn _databinding_add_data_container_by_hash(p0: i32, p1: Hash) -> Hash {
    invoke(0xA4497DA86744EBCB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DATABINDING::_DATABINDING_ADD_DATA_CONTAINER_FROM_PATH_BY_HASH` — Native ID `0x8717141B28246B54` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingAddDataContainerFromPathByHash`
/// - C++ signature: `Hash _DATABINDING_ADD_DATA_CONTAINER_FROM_PATH_BY_HASH(Any p0, Hash p1)`
#[doc(alias = "_DATABINDING_ADD_DATA_CONTAINER_FROM_PATH_BY_HASH")]
#[doc(alias = "_DatabindingAddDataContainerFromPathByHash")]
#[inline]
pub fn _databinding_add_data_container_from_path_by_hash(p0: Any, p1: Hash) -> Hash {
    invoke(0x8717141B28246B54, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DATABINDING::_DATABINDING_ADD_DATA_INT_BY_HASH` — Native ID `0x0BCAF521D9806AD8` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingAddDataIntByHash`
/// - C++ signature: `Hash _DATABINDING_ADD_DATA_INT_BY_HASH(int p0, Hash p1, int p2)`
#[doc(alias = "_DATABINDING_ADD_DATA_INT_BY_HASH")]
#[doc(alias = "_DatabindingAddDataIntByHash")]
#[inline]
pub fn _databinding_add_data_int_by_hash(p0: i32, p1: Hash, p2: i32) -> Hash {
    invoke(0x0BCAF521D9806AD8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `DATABINDING::_DATABINDING_READ_DATA_BOOL` — Native ID `0x92832914A11042B4` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingReadDataBool`
/// - C++ signature: `BOOL _DATABINDING_READ_DATA_BOOL(int p0)`
#[doc(alias = "_DATABINDING_READ_DATA_BOOL")]
#[doc(alias = "_DatabindingReadDataBool")]
#[inline]
pub fn _databinding_read_data_bool(p0: i32) -> bool {
    invoke(0x92832914A11042B4, |args| {
        push_arg(args, &p0);
    })
}

/// `DATABINDING::_DATABINDING_REMOVE_DATA_ENTRY` — Native ID `0xFABE0D25F5166C72` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingRemoveDataEntry`
/// - C++ signature: `void _DATABINDING_REMOVE_DATA_ENTRY(Hash p0)`
#[doc(alias = "_DATABINDING_REMOVE_DATA_ENTRY")]
#[doc(alias = "_DatabindingRemoveDataEntry")]
#[inline]
pub fn _databinding_remove_data_entry(p0: Hash) {
    invoke(0xFABE0D25F5166C72, |args| {
        push_arg(args, &p0);
    })
}

/// `DATABINDING::_DATABINDING_WRITE_DATA_BOOL` — Native ID `0x6EFB988F547774B4` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingWriteDataBool`
/// - C++ signature: `void _DATABINDING_WRITE_DATA_BOOL(int p0, BOOL p1)`
#[doc(alias = "_DATABINDING_WRITE_DATA_BOOL")]
#[doc(alias = "_DatabindingWriteDataBool")]
#[inline]
pub fn _databinding_write_data_bool(p0: i32, p1: bool) {
    invoke(0x6EFB988F547774B4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DATABINDING::_DATABINDING_WRITE_DATA_FLOAT` — Native ID `0x14EA256C20AFB413` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingWriteDataFloat`
/// - C++ signature: `void _DATABINDING_WRITE_DATA_FLOAT(int p0, float p1)`
#[doc(alias = "_DATABINDING_WRITE_DATA_FLOAT")]
#[doc(alias = "_DatabindingWriteDataFloat")]
#[inline]
pub fn _databinding_write_data_float(p0: i32, p1: f32) {
    invoke(0x14EA256C20AFB413, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DATABINDING::_DATABINDING_WRITE_DATA_INT` — Native ID `0xC8994726CCA3C094` (`guide`).
///
/// - FiveM Lua alias: `_DatabindingWriteDataInt`
/// - C++ signature: `void _DATABINDING_WRITE_DATA_INT(int p0, int p1)`
#[doc(alias = "_DATABINDING_WRITE_DATA_INT")]
#[doc(alias = "_DatabindingWriteDataInt")]
#[inline]
pub fn _databinding_write_data_int(p0: i32, p1: i32) {
    invoke(0xC8994726CCA3C094, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
