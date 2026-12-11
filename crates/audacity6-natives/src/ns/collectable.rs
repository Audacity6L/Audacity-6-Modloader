//! GTA VI `COLLECTABLE` native functions (8 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `COLLECTABLE::_COLLECTABLE_CATEGORY_GET_NUM_COLLECTABLES` — Native ID `0x9D152BCB9D354824` (`guide`).
///
/// - FiveM Lua alias: `_CollectableCategoryGetNumCollectables`
/// - C++ signature: `int _COLLECTABLE_CATEGORY_GET_NUM_COLLECTABLES(Hash p0, Hash p1)`
#[doc(alias = "_COLLECTABLE_CATEGORY_GET_NUM_COLLECTABLES")]
#[doc(alias = "_CollectableCategoryGetNumCollectables")]
#[inline]
pub fn _collectable_category_get_num_collectables(p0: Hash, p1: Hash) -> i32 {
    invoke(0x9D152BCB9D354824, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `COLLECTABLE::_COLLECTABLE_CATEGORY_GET_NUM_FOUND` — Native ID `0x2FF01EA5AB9E37DE` (`guide`).
///
/// - FiveM Lua alias: `_CollectableCategoryGetNumFound`
/// - C++ signature: `int _COLLECTABLE_CATEGORY_GET_NUM_FOUND(Hash p0, Hash p1)`
#[doc(alias = "_COLLECTABLE_CATEGORY_GET_NUM_FOUND")]
#[doc(alias = "_CollectableCategoryGetNumFound")]
#[inline]
pub fn _collectable_category_get_num_found(p0: Hash, p1: Hash) -> i32 {
    invoke(0x2FF01EA5AB9E37DE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `COLLECTABLE::_COLLECTABLE_CATEGORY_GET_NUM_TURNED_IN` — Native ID `0xB6EC5FB8C59A0B7B` (`guide`).
///
/// - FiveM Lua alias: `_CollectableCategoryGetNumTurnedIn`
/// - C++ signature: `int _COLLECTABLE_CATEGORY_GET_NUM_TURNED_IN(Hash p0, Hash p1)`
#[doc(alias = "_COLLECTABLE_CATEGORY_GET_NUM_TURNED_IN")]
#[doc(alias = "_CollectableCategoryGetNumTurnedIn")]
#[inline]
pub fn _collectable_category_get_num_turned_in(p0: Hash, p1: Hash) -> i32 {
    invoke(0xB6EC5FB8C59A0B7B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `COLLECTABLE::_COLLECTABLE_GET_CATEGORY` — Native ID `0xE5A161098DA2AD0D` (`guide`).
///
/// - FiveM Lua alias: `_CollectableGetCategory`
/// - C++ signature: `Hash _COLLECTABLE_GET_CATEGORY(Hash p0)`
#[doc(alias = "_COLLECTABLE_GET_CATEGORY")]
#[doc(alias = "_CollectableGetCategory")]
#[inline]
pub fn _collectable_get_category(p0: Hash) -> Hash {
    invoke(0xE5A161098DA2AD0D, |args| {
        push_arg(args, &p0);
    })
}

/// `COLLECTABLE::_COLLECTABLE_GET_NUM_FOUND` — Native ID `0xB2C37E9607C2C225` (`guide`).
///
/// - FiveM Lua alias: `_CollectableGetNumFound`
/// - C++ signature: `int _COLLECTABLE_GET_NUM_FOUND(Hash p0)`
#[doc(alias = "_COLLECTABLE_GET_NUM_FOUND")]
#[doc(alias = "_CollectableGetNumFound")]
#[inline]
pub fn _collectable_get_num_found(p0: Hash) -> i32 {
    invoke(0xB2C37E9607C2C225, |args| {
        push_arg(args, &p0);
    })
}

/// `COLLECTABLE::_COLLECTABLE_GET_NUM_TURNED_IN` — Native ID `0x2BB9115365FC0DD5` (`guide`).
///
/// - FiveM Lua alias: `_CollectableGetNumTurnedIn`
/// - C++ signature: `int _COLLECTABLE_GET_NUM_TURNED_IN(Hash p0)`
#[doc(alias = "_COLLECTABLE_GET_NUM_TURNED_IN")]
#[doc(alias = "_CollectableGetNumTurnedIn")]
#[inline]
pub fn _collectable_get_num_turned_in(p0: Hash) -> i32 {
    invoke(0x2BB9115365FC0DD5, |args| {
        push_arg(args, &p0);
    })
}

/// `COLLECTABLE::_COLLECTABLE_GET_SUBCATEGORY` — Native ID `0x99A897B09FAD4B21` (`guide`).
///
/// - FiveM Lua alias: `_CollectableGetSubcategory`
/// - C++ signature: `Hash _COLLECTABLE_GET_SUBCATEGORY(Hash p0)`
#[doc(alias = "_COLLECTABLE_GET_SUBCATEGORY")]
#[doc(alias = "_CollectableGetSubcategory")]
#[inline]
pub fn _collectable_get_subcategory(p0: Hash) -> Hash {
    invoke(0x99A897B09FAD4B21, |args| {
        push_arg(args, &p0);
    })
}

/// `COLLECTABLE::_COLLECTABLE_INCREMENT_NUM_FOUND` — Native ID `0x0C793668C159D1A9` (`guide`).
///
/// - FiveM Lua alias: `_CollectableIncrementNumFound`
/// - C++ signature: `void _COLLECTABLE_INCREMENT_NUM_FOUND(Hash p0, int p1)`
#[doc(alias = "_COLLECTABLE_INCREMENT_NUM_FOUND")]
#[doc(alias = "_CollectableIncrementNumFound")]
#[inline]
pub fn _collectable_increment_num_found(p0: Hash, p1: i32) {
    invoke(0x0C793668C159D1A9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
