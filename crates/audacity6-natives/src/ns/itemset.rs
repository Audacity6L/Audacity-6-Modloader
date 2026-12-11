//! GTA VI `ITEMSET` native functions (7 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `ITEMSET::CREATE_ITEMSET` — Native ID `0xCCDFF9A55E50E9F7` (`corroborated`).
///
/// - FiveM Lua alias: `CreateItemset`
/// - C++ signature: `int CREATE_ITEMSET(BOOL p0)`
#[doc(alias = "CREATE_ITEMSET")]
#[doc(alias = "CreateItemset")]
#[inline]
pub fn create_itemset(p0: bool) -> i32 {
    invoke(0xCCDFF9A55E50E9F7, |args| {
        push_arg(args, &p0);
    })
}

/// `ITEMSET::DESTROY_ITEMSET` — Native ID `0xEFAB646D8ED43960` (`corroborated`).
///
/// - FiveM Lua alias: `DestroyItemset`
/// - C++ signature: `void DESTROY_ITEMSET(int p0)`
#[doc(alias = "DESTROY_ITEMSET")]
#[doc(alias = "DestroyItemset")]
#[inline]
pub fn destroy_itemset(p0: i32) {
    invoke(0xEFAB646D8ED43960, |args| {
        push_arg(args, &p0);
    })
}

/// `ITEMSET::GET_INDEXED_ITEM_IN_ITEMSET` — Native ID `0xF05489EDD8A5D1D3` (`corroborated`).
///
/// - FiveM Lua alias: `GetIndexedItemInItemset`
/// - C++ signature: `int GET_INDEXED_ITEM_IN_ITEMSET(int p0, int p1)`
#[doc(alias = "GET_INDEXED_ITEM_IN_ITEMSET")]
#[doc(alias = "GetIndexedItemInItemset")]
#[inline]
pub fn get_indexed_item_in_itemset(p0: i32, p1: i32) -> i32 {
    invoke(0xF05489EDD8A5D1D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMSET::GET_ITEMSET_SIZE` — Native ID `0x539FE756AA0D1C8A` (`corroborated`).
///
/// - FiveM Lua alias: `GetItemsetSize`
/// - C++ signature: `int GET_ITEMSET_SIZE(int p0)`
#[doc(alias = "GET_ITEMSET_SIZE")]
#[doc(alias = "GetItemsetSize")]
#[inline]
pub fn get_itemset_size(p0: i32) -> i32 {
    invoke(0x539FE756AA0D1C8A, |args| {
        push_arg(args, &p0);
    })
}

/// `ITEMSET::IS_ITEMSET_VALID` — Native ID `0xAC10A3892CF89A2E` (`corroborated`).
///
/// - FiveM Lua alias: `IsItemsetValid`
/// - C++ signature: `BOOL IS_ITEMSET_VALID(int p0)`
#[doc(alias = "IS_ITEMSET_VALID")]
#[doc(alias = "IsItemsetValid")]
#[inline]
pub fn is_itemset_valid(p0: i32) -> bool {
    invoke(0xAC10A3892CF89A2E, |args| {
        push_arg(args, &p0);
    })
}

/// `ITEMSET::REMOVE_FROM_ITEMSET` — Native ID `0x4BD623DB3A455BCD` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveFromItemset`
/// - C++ signature: `void REMOVE_FROM_ITEMSET(int p0, int p1)`
#[doc(alias = "REMOVE_FROM_ITEMSET")]
#[doc(alias = "RemoveFromItemset")]
#[inline]
pub fn remove_from_itemset(p0: i32, p1: i32) {
    invoke(0x4BD623DB3A455BCD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMSET::_CLEAR_ITEMSET` — Native ID `0xF6411EB9DF5B40F1` (`guide`).
///
/// - FiveM Lua alias: `_ClearItemset`
/// - C++ signature: `void _CLEAR_ITEMSET(int p0)`
#[doc(alias = "_CLEAR_ITEMSET")]
#[doc(alias = "_ClearItemset")]
#[inline]
pub fn _clear_itemset(p0: i32) {
    invoke(0xF6411EB9DF5B40F1, |args| {
        push_arg(args, &p0);
    })
}
