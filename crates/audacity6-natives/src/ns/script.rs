//! GTA VI `SCRIPT` native functions (39 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `SCRIPT::DOES_SCRIPT_EXIST` — Native ID `0xA30F4C78C1697E9D` (`inferred-high`).
///
/// - FiveM Lua alias: `DoesScriptExist`
/// - C++ signature: `BOOL DOES_SCRIPT_EXIST(int p0)`
#[doc(alias = "DOES_SCRIPT_EXIST")]
#[doc(alias = "DoesScriptExist")]
#[inline]
pub fn does_script_exist(p0: i32) -> bool {
    invoke(0xA30F4C78C1697E9D, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::DOES_SCRIPT_WITH_NAME_HASH_EXIST` — Native ID `0x609D7D7B5CB1768B` (`corroborated`).
///
/// - FiveM Lua alias: `DoesScriptWithNameHashExist`
/// - C++ signature: `BOOL DOES_SCRIPT_WITH_NAME_HASH_EXIST(Hash p0)`
#[doc(alias = "DOES_SCRIPT_WITH_NAME_HASH_EXIST")]
#[doc(alias = "DoesScriptWithNameHashExist")]
#[inline]
pub fn does_script_with_name_hash_exist(p0: Hash) -> bool {
    invoke(0x609D7D7B5CB1768B, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::GET_HASH_OF_THIS_SCRIPT_NAME` — Native ID `0xA3D9B69F43D36D80` (`corroborated`).
///
/// - FiveM Lua alias: `GetHashOfThisScriptName`
/// - C++ signature: `Hash GET_HASH_OF_THIS_SCRIPT_NAME()`
#[doc(alias = "GET_HASH_OF_THIS_SCRIPT_NAME")]
#[doc(alias = "GetHashOfThisScriptName")]
#[inline]
pub fn get_hash_of_this_script_name() -> Hash {
    invoke(0xA3D9B69F43D36D80, |_| {})
}

/// `SCRIPT::GET_ID_OF_THIS_THREAD` — Native ID `0x9410969FAAADA3CB` (`corroborated`).
///
/// - FiveM Lua alias: `GetIdOfThisThread`
/// - C++ signature: `int GET_ID_OF_THIS_THREAD()`
#[doc(alias = "GET_ID_OF_THIS_THREAD")]
#[doc(alias = "GetIdOfThisThread")]
#[inline]
pub fn get_id_of_this_thread() -> i32 {
    invoke(0x9410969FAAADA3CB, |_| {})
}

/// `SCRIPT::IS_THREAD_ACTIVE` — Native ID `0x27059BE8B91651C9` (`corroborated`).
///
/// - FiveM Lua alias: `IsThreadActive`
/// - C++ signature: `BOOL IS_THREAD_ACTIVE(int p0, BOOL p1)`
#[doc(alias = "IS_THREAD_ACTIVE")]
#[doc(alias = "IsThreadActive")]
#[inline]
pub fn is_thread_active(p0: i32, p1: bool) -> bool {
    invoke(0x27059BE8B91651C9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::IS_THREAD_EXIT_REQUESTED` — Native ID `0x1CF8044161B109EA` (`corroborated`).
///
/// - FiveM Lua alias: `IsThreadExitRequested`
/// - C++ signature: `BOOL IS_THREAD_EXIT_REQUESTED()`
#[doc(alias = "IS_THREAD_EXIT_REQUESTED")]
#[doc(alias = "IsThreadExitRequested")]
#[inline]
pub fn is_thread_exit_requested() -> bool {
    invoke(0x1CF8044161B109EA, |_| {})
}

/// `SCRIPT::SCRIPT_THREAD_ITERATOR_GET_NEXT_THREAD_ID` — Native ID `0x817C8283C31C04E9` (`corroborated`).
///
/// - FiveM Lua alias: `ScriptThreadIteratorGetNextThreadId`
/// - C++ signature: `int SCRIPT_THREAD_ITERATOR_GET_NEXT_THREAD_ID()`
#[doc(alias = "SCRIPT_THREAD_ITERATOR_GET_NEXT_THREAD_ID")]
#[doc(alias = "ScriptThreadIteratorGetNextThreadId")]
#[inline]
pub fn script_thread_iterator_get_next_thread_id() -> i32 {
    invoke(0x817C8283C31C04E9, |_| {})
}

/// `SCRIPT::SCRIPT_THREAD_ITERATOR_RESET` — Native ID `0x232797B2C6C7D147` (`corroborated`).
///
/// - FiveM Lua alias: `ScriptThreadIteratorReset`
/// - C++ signature: `void SCRIPT_THREAD_ITERATOR_RESET()`
#[doc(alias = "SCRIPT_THREAD_ITERATOR_RESET")]
#[doc(alias = "ScriptThreadIteratorReset")]
#[inline]
pub fn script_thread_iterator_reset() {
    invoke(0x232797B2C6C7D147, |_| {})
}

/// `SCRIPT::SET_NO_LOADING_SCREEN` — Native ID `0x55FC706AA347CEA9` (`corroborated`).
///
/// - FiveM Lua alias: `SetNoLoadingScreen`
/// - C++ signature: `void SET_NO_LOADING_SCREEN(BOOL p0)`
#[doc(alias = "SET_NO_LOADING_SCREEN")]
#[doc(alias = "SetNoLoadingScreen")]
#[inline]
pub fn set_no_loading_screen(p0: bool) {
    invoke(0x55FC706AA347CEA9, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::SET_SCRIPT_WITH_NAME_HASH_AS_NO_LONGER_NEEDED` — Native ID `0x9837C9E1AF8DC5EA` (`corroborated`).
///
/// - FiveM Lua alias: `SetScriptWithNameHashAsNoLongerNeeded`
/// - C++ signature: `void SET_SCRIPT_WITH_NAME_HASH_AS_NO_LONGER_NEEDED(Hash p0)`
#[doc(alias = "SET_SCRIPT_WITH_NAME_HASH_AS_NO_LONGER_NEEDED")]
#[doc(alias = "SetScriptWithNameHashAsNoLongerNeeded")]
#[inline]
pub fn set_script_with_name_hash_as_no_longer_needed(p0: Hash) {
    invoke(0x9837C9E1AF8DC5EA, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::SHUTDOWN_LOADING_SCREEN` — Native ID `0x7779252003E86281` (`corroborated`).
///
/// - FiveM Lua alias: `ShutdownLoadingScreen`
/// - C++ signature: `void SHUTDOWN_LOADING_SCREEN()`
#[doc(alias = "SHUTDOWN_LOADING_SCREEN")]
#[doc(alias = "ShutdownLoadingScreen")]
#[inline]
pub fn shutdown_loading_screen() {
    invoke(0x7779252003E86281, |_| {})
}

/// `SCRIPT::TERMINATE_THREAD` — Native ID `0xBF15E5AD7812AD51` (`corroborated`).
///
/// - FiveM Lua alias: `TerminateThread`
/// - C++ signature: `void TERMINATE_THREAD(int p0)`
#[doc(alias = "TERMINATE_THREAD")]
#[doc(alias = "TerminateThread")]
#[inline]
pub fn terminate_thread(p0: i32) {
    invoke(0xBF15E5AD7812AD51, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_AREA_COORDS` — Native ID `0xF77F6F37AB9B41BA` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetAreaCoords`
/// - C++ signature: `Vector3 VI_GET_AREA_COORDS(int p0)`
#[doc(alias = "VI_GET_AREA_COORDS")]
#[doc(alias = "ViGetAreaCoords")]
#[inline]
pub fn vi_get_area_coords(p0: i32) -> Vector3 {
    invoke(0xF77F6F37AB9B41BA, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_AREA_BY_NAME` — Native ID `0x2C024B662D58A645` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptAreaByName`
/// - C++ signature: `int VI_GET_SCRIPT_AREA_BY_NAME(int p0)`
#[doc(alias = "VI_GET_SCRIPT_AREA_BY_NAME")]
#[doc(alias = "ViGetScriptAreaByName")]
#[inline]
pub fn vi_get_script_area_by_name(p0: i32) -> i32 {
    invoke(0x2C024B662D58A645, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_ARRAY_BY_NAME` — Native ID `0x131BB29DFA1DB33C` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptArrayByName`
/// - C++ signature: `Any VI_GET_SCRIPT_ARRAY_BY_NAME(Hash p0)`
#[doc(alias = "VI_GET_SCRIPT_ARRAY_BY_NAME")]
#[doc(alias = "ViGetScriptArrayByName")]
#[inline]
pub fn vi_get_script_array_by_name(p0: Hash) -> Any {
    invoke(0x131BB29DFA1DB33C, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_ARRAY_ELEMENT_BY_NAME` — Native ID `0xA74F3E653F07CF97` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptArrayElementByName`
/// - C++ signature: `int VI_GET_SCRIPT_ARRAY_ELEMENT_BY_NAME(Hash p0, int p1)`
#[doc(alias = "VI_GET_SCRIPT_ARRAY_ELEMENT_BY_NAME")]
#[doc(alias = "ViGetScriptArrayElementByName")]
#[inline]
pub fn vi_get_script_array_element_by_name(p0: Hash, p1: i32) -> i32 {
    invoke(0xA74F3E653F07CF97, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_ARRAY_LENGTH_BY_NAME` — Native ID `0xD7871DF8F0309F1A` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptArrayLengthByName`
/// - C++ signature: `int VI_GET_SCRIPT_ARRAY_LENGTH_BY_NAME(Hash p0)`
#[doc(alias = "VI_GET_SCRIPT_ARRAY_LENGTH_BY_NAME")]
#[doc(alias = "ViGetScriptArrayLengthByName")]
#[inline]
pub fn vi_get_script_array_length_by_name(p0: Hash) -> i32 {
    invoke(0xD7871DF8F0309F1A, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_ENTITY_BY_NAME` — Native ID `0x35AC71F2B30D834B` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptEntityByName`
/// - C++ signature: `Entity VI_GET_SCRIPT_ENTITY_BY_NAME(Hash p0)`
#[doc(alias = "VI_GET_SCRIPT_ENTITY_BY_NAME")]
#[doc(alias = "ViGetScriptEntityByName")]
#[inline]
pub fn vi_get_script_entity_by_name(p0: Hash) -> Entity {
    invoke(0x35AC71F2B30D834B, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_INDEX_BY_NAME` — Native ID `0x56681708268EE031` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptIndexByName`
/// - C++ signature: `int VI_GET_SCRIPT_INDEX_BY_NAME(Hash p0)`
#[doc(alias = "VI_GET_SCRIPT_INDEX_BY_NAME")]
#[doc(alias = "ViGetScriptIndexByName")]
#[inline]
pub fn vi_get_script_index_by_name(p0: Hash) -> i32 {
    invoke(0x56681708268EE031, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_PERSCHAR_BY_NAME` — Native ID `0x3A50DE2EA1CAA9DD` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptPerscharByName`
/// - C++ signature: `Entity VI_GET_SCRIPT_PERSCHAR_BY_NAME(Hash p0)`
#[doc(alias = "VI_GET_SCRIPT_PERSCHAR_BY_NAME")]
#[doc(alias = "ViGetScriptPerscharByName")]
#[inline]
pub fn vi_get_script_perschar_by_name(p0: Hash) -> Entity {
    invoke(0x3A50DE2EA1CAA9DD, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_PROP_BY_NAME` — Native ID `0x50B831D1E99F53A5` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptPropByName`
/// - C++ signature: `Entity VI_GET_SCRIPT_PROP_BY_NAME(Hash p0)`
#[doc(alias = "VI_GET_SCRIPT_PROP_BY_NAME")]
#[doc(alias = "ViGetScriptPropByName")]
#[inline]
pub fn vi_get_script_prop_by_name(p0: Hash) -> Entity {
    invoke(0x50B831D1E99F53A5, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_GET_SCRIPT_VEHICLE_BY_NAME` — Native ID `0xEB4FCC8E8A932C82` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetScriptVehicleByName`
/// - C++ signature: `Entity VI_GET_SCRIPT_VEHICLE_BY_NAME(Hash p0)`
#[doc(alias = "VI_GET_SCRIPT_VEHICLE_BY_NAME")]
#[doc(alias = "ViGetScriptVehicleByName")]
#[inline]
pub fn vi_get_script_vehicle_by_name(p0: Hash) -> Entity {
    invoke(0xEB4FCC8E8A932C82, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::VI_IS_POINT_IN_AREA` — Native ID `0x0EC7D28323E8FF56` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViIsPointInArea`
/// - C++ signature: `BOOL VI_IS_POINT_IN_AREA(int p0, Vector3 p1)`
#[doc(alias = "VI_IS_POINT_IN_AREA")]
#[doc(alias = "ViIsPointInArea")]
#[inline]
pub fn vi_is_point_in_area(p0: i32, p1: Vector3) -> bool {
    invoke(0x0EC7D28323E8FF56, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::VI_SET_SCRIPT_ENTITY_BY_NAME` — Native ID `0x9C8B8128C3FA0054` (`inferred-high`).
///
/// - FiveM Lua alias: `ViSetScriptEntityByName`
/// - C++ signature: `BOOL VI_SET_SCRIPT_ENTITY_BY_NAME(Hash p0, Entity p1)`
#[doc(alias = "VI_SET_SCRIPT_ENTITY_BY_NAME")]
#[doc(alias = "ViSetScriptEntityByName")]
#[inline]
pub fn vi_set_script_entity_by_name(p0: Hash, p1: Entity) -> bool {
    invoke(0x9C8B8128C3FA0054, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::VI_SET_SCRIPT_PROP_BY_NAME` — Native ID `0x81A8462CE17BB2C0` (`inferred-high`).
///
/// - FiveM Lua alias: `ViSetScriptPropByName`
/// - C++ signature: `BOOL VI_SET_SCRIPT_PROP_BY_NAME(Hash p0, Entity p1)`
#[doc(alias = "VI_SET_SCRIPT_PROP_BY_NAME")]
#[doc(alias = "ViSetScriptPropByName")]
#[inline]
pub fn vi_set_script_prop_by_name(p0: Hash, p1: Entity) -> bool {
    invoke(0x81A8462CE17BB2C0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::VI_SET_SCRIPT_VEHICLE_BY_NAME` — Native ID `0x926D3FF8C25A2A61` (`inferred-high`).
///
/// - FiveM Lua alias: `ViSetScriptVehicleByName`
/// - C++ signature: `BOOL VI_SET_SCRIPT_VEHICLE_BY_NAME(Hash p0, Entity p1)`
#[doc(alias = "VI_SET_SCRIPT_VEHICLE_BY_NAME")]
#[doc(alias = "ViSetScriptVehicleByName")]
#[inline]
pub fn vi_set_script_vehicle_by_name(p0: Hash, p1: Entity) -> bool {
    invoke(0x926D3FF8C25A2A61, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::_0x03ED278E087DC09F` — Native ID `0x03ED278E087DC09F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x03ED278E087DC09F`
/// - C++ signature: `void _0x03ED278E087DC09F(Hash p0, Any p1, BOOL p2)`
#[doc(alias = "_0x03ED278E087DC09F")]
#[doc(alias = "N_0x03ED278E087DC09F")]
#[inline]
pub fn _0x03ed278e087dc09f(p0: Hash, p1: Any, p2: bool) {
    invoke(0x03ED278E087DC09F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `SCRIPT::_0x1BB5DAAD21AA23D1` — Native ID `0x1BB5DAAD21AA23D1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1BB5DAAD21AA23D1`
/// - C++ signature: `int _0x1BB5DAAD21AA23D1(Vector3 p0)`
#[doc(alias = "_0x1BB5DAAD21AA23D1")]
#[doc(alias = "N_0x1BB5DAAD21AA23D1")]
#[inline]
pub fn _0x1bb5daad21aa23d1(p0: Vector3) -> i32 {
    invoke(0x1BB5DAAD21AA23D1, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::_0x34C4F8991623E404` — Native ID `0x34C4F8991623E404` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x34C4F8991623E404`
/// - C++ signature: `void _0x34C4F8991623E404(Any p0)`
#[doc(alias = "_0x34C4F8991623E404")]
#[doc(alias = "N_0x34C4F8991623E404")]
#[inline]
pub fn _0x34c4f8991623e404(p0: Any) {
    invoke(0x34C4F8991623E404, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::_0x42781B0042461BAD` — Native ID `0x42781B0042461BAD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x42781B0042461BAD`
/// - C++ signature: `BOOL _0x42781B0042461BAD(Entity p0, Any p1)`
#[doc(alias = "_0x42781B0042461BAD")]
#[doc(alias = "N_0x42781B0042461BAD")]
#[inline]
pub fn _0x42781b0042461bad(p0: Entity, p1: Any) -> bool {
    invoke(0x42781B0042461BAD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::_0x6A1E5D2F30F2398B` — Native ID `0x6A1E5D2F30F2398B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A1E5D2F30F2398B`
/// - C++ signature: `Hash _0x6A1E5D2F30F2398B(Hash p0, int p1)`
#[doc(alias = "_0x6A1E5D2F30F2398B")]
#[doc(alias = "N_0x6A1E5D2F30F2398B")]
#[inline]
pub fn _0x6a1e5d2f30f2398b(p0: Hash, p1: i32) -> Hash {
    invoke(0x6A1E5D2F30F2398B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::_0x969E32AABA75C352` — Native ID `0x969E32AABA75C352` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x969E32AABA75C352`
/// - C++ signature: `BOOL _0x969E32AABA75C352(int p0, int p1, int p2, Entity p3, Any p4)`
#[doc(alias = "_0x969E32AABA75C352")]
#[doc(alias = "N_0x969E32AABA75C352")]
#[inline]
pub fn _0x969e32aaba75c352(p0: i32, p1: i32, p2: i32, p3: Entity, p4: Any) -> bool {
    invoke(0x969E32AABA75C352, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `SCRIPT::_0x9F6BE602193BA61B` — Native ID `0x9F6BE602193BA61B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9F6BE602193BA61B`
/// - C++ signature: `void _0x9F6BE602193BA61B(int p0, int p1, int p2, Entity p3, Any p4)`
#[doc(alias = "_0x9F6BE602193BA61B")]
#[doc(alias = "N_0x9F6BE602193BA61B")]
#[inline]
pub fn _0x9f6be602193ba61b(p0: i32, p1: i32, p2: i32, p3: Entity, p4: Any) {
    invoke(0x9F6BE602193BA61B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `SCRIPT::_0xA1CFFEF1A3F42846` — Native ID `0xA1CFFEF1A3F42846` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA1CFFEF1A3F42846`
/// - C++ signature: `void _0xA1CFFEF1A3F42846(int p0, int p1)`
#[doc(alias = "_0xA1CFFEF1A3F42846")]
#[doc(alias = "N_0xA1CFFEF1A3F42846")]
#[inline]
pub fn _0xa1cffef1a3f42846(p0: i32, p1: i32) {
    invoke(0xA1CFFEF1A3F42846, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `SCRIPT::_0xC20997AF2658F6AD` — Native ID `0xC20997AF2658F6AD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC20997AF2658F6AD`
/// - C++ signature: `BOOL _0xC20997AF2658F6AD(int p0, int p1, Any p2)`
#[doc(alias = "_0xC20997AF2658F6AD")]
#[doc(alias = "N_0xC20997AF2658F6AD")]
#[inline]
pub fn _0xc20997af2658f6ad(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xC20997AF2658F6AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `SCRIPT::_0xE4F7CE1717B715B2` — Native ID `0xE4F7CE1717B715B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE4F7CE1717B715B2`
/// - C++ signature: `BOOL _0xE4F7CE1717B715B2(Hash p0, int p1, Any p2)`
#[doc(alias = "_0xE4F7CE1717B715B2")]
#[doc(alias = "N_0xE4F7CE1717B715B2")]
#[inline]
pub fn _0xe4f7ce1717b715b2(p0: Hash, p1: i32, p2: Any) -> bool {
    invoke(0xE4F7CE1717B715B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `SCRIPT::_0xEF59D745E01C1081` — Native ID `0xEF59D745E01C1081` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF59D745E01C1081`
/// - C++ signature: `void _0xEF59D745E01C1081(Hash p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xEF59D745E01C1081")]
#[doc(alias = "N_0xEF59D745E01C1081")]
#[inline]
pub fn _0xef59d745e01c1081(p0: Hash, p1: bool, p2: bool, p3: bool) {
    invoke(0xEF59D745E01C1081, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `SCRIPT::_GET_HASH_OF_THREAD` — Native ID `0xCA4D7C2F8DB34762` (`guide`).
///
/// - FiveM Lua alias: `_GetHashOfThread`
/// - C++ signature: `Hash _GET_HASH_OF_THREAD(int p0)`
#[doc(alias = "_GET_HASH_OF_THREAD")]
#[doc(alias = "_GetHashOfThread")]
#[inline]
pub fn _get_hash_of_thread(p0: i32) -> Hash {
    invoke(0xCA4D7C2F8DB34762, |args| {
        push_arg(args, &p0);
    })
}

/// `SCRIPT::_REQUEST_THREAD_EXIT` — Native ID `0xA8529B93821B9BCE` (`guide`).
///
/// - FiveM Lua alias: `_RequestThreadExit`
/// - C++ signature: `void _REQUEST_THREAD_EXIT(int p0)`
#[doc(alias = "_REQUEST_THREAD_EXIT")]
#[doc(alias = "_RequestThreadExit")]
#[inline]
pub fn _request_thread_exit(p0: i32) {
    invoke(0xA8529B93821B9BCE, |args| {
        push_arg(args, &p0);
    })
}
