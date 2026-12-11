//! GTA VI `DATAFILE` native functions (4 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `DATAFILE::PARSEDDATA_IS_FILE_LOADED` — Native ID `0x2B9FD3899FC53CA0` (`corroborated`).
///
/// - FiveM Lua alias: `ParseddataIsFileLoaded`
/// - C++ signature: `BOOL PARSEDDATA_IS_FILE_LOADED(int p0)`
#[doc(alias = "PARSEDDATA_IS_FILE_LOADED")]
#[doc(alias = "ParseddataIsFileLoaded")]
#[inline]
pub fn parseddata_is_file_loaded(p0: i32) -> bool {
    invoke(0x2B9FD3899FC53CA0, |args| {
        push_arg(args, &p0);
    })
}

/// `DATAFILE::_PARSEDDATA_GET_NUM_CHILDREN` — Native ID `0xAE6A18549414E972` (`guide`).
///
/// - FiveM Lua alias: `_ParseddataGetNumChildren`
/// - C++ signature: `int _PARSEDDATA_GET_NUM_CHILDREN(int p0, int p1)`
#[doc(alias = "_PARSEDDATA_GET_NUM_CHILDREN")]
#[doc(alias = "_ParseddataGetNumChildren")]
#[inline]
pub fn _parseddata_get_num_children(p0: i32, p1: i32) -> i32 {
    invoke(0xAE6A18549414E972, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `DATAFILE::_PARSEDDATA_LOAD_FILE_HASH` — Native ID `0xA0EA9D0D2682726F` (`guide`).
///
/// - FiveM Lua alias: `_ParseddataLoadFileHash`
/// - C++ signature: `int _PARSEDDATA_LOAD_FILE_HASH(Hash p0)`
#[doc(alias = "_PARSEDDATA_LOAD_FILE_HASH")]
#[doc(alias = "_ParseddataLoadFileHash")]
#[inline]
pub fn _parseddata_load_file_hash(p0: Hash) -> i32 {
    invoke(0xA0EA9D0D2682726F, |args| {
        push_arg(args, &p0);
    })
}

/// `DATAFILE::_PARSEDDATA_UNLOAD_FILE` — Native ID `0x3FA07E46ED6A980F` (`guide`).
///
/// - FiveM Lua alias: `_ParseddataUnloadFile`
/// - C++ signature: `void _PARSEDDATA_UNLOAD_FILE(int p0)`
#[doc(alias = "_PARSEDDATA_UNLOAD_FILE")]
#[doc(alias = "_ParseddataUnloadFile")]
#[inline]
pub fn _parseddata_unload_file(p0: i32) {
    invoke(0x3FA07E46ED6A980F, |args| {
        push_arg(args, &p0);
    })
}
