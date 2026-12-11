//! GTA VI `NETWORK` native functions (80 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `NETWORK::GET_NETWORK_TIME` — Native ID `0x605594B785AB7801` (`corroborated`).
///
/// - FiveM Lua alias: `GetNetworkTime`
/// - C++ signature: `int GET_NETWORK_TIME()`
#[doc(alias = "GET_NETWORK_TIME")]
#[doc(alias = "GetNetworkTime")]
#[inline]
pub fn get_network_time() -> i32 {
    invoke(0x605594B785AB7801, |_| {})
}

/// `NETWORK::GET_NETWORK_TIME_ACCURATE` — Native ID `0x06DFF16076FDC044` (`corroborated`).
///
/// - FiveM Lua alias: `GetNetworkTimeAccurate`
/// - C++ signature: `int GET_NETWORK_TIME_ACCURATE()`
#[doc(alias = "GET_NETWORK_TIME_ACCURATE")]
#[doc(alias = "GetNetworkTimeAccurate")]
#[inline]
pub fn get_network_time_accurate() -> i32 {
    invoke(0x06DFF16076FDC044, |_| {})
}

/// `NETWORK::GET_TIME_DIFFERENCE` — Native ID `0xE2B9000F5D3903FC` (`corroborated`).
///
/// - FiveM Lua alias: `GetTimeDifference`
/// - C++ signature: `int GET_TIME_DIFFERENCE(int p0, int p1)`
#[doc(alias = "GET_TIME_DIFFERENCE")]
#[doc(alias = "GetTimeDifference")]
#[inline]
pub fn get_time_difference(p0: i32, p1: i32) -> i32 {
    invoke(0xE2B9000F5D3903FC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::NETWORK_ARE_HANDLES_THE_SAME` — Native ID `0x1EEF0DE8A8245FB6` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkAreHandlesTheSame`
/// - C++ signature: `BOOL NETWORK_ARE_HANDLES_THE_SAME(Any p0, Any p1)`
#[doc(alias = "NETWORK_ARE_HANDLES_THE_SAME")]
#[doc(alias = "NetworkAreHandlesTheSame")]
#[inline]
pub fn network_are_handles_the_same(p0: Any, p1: Any) -> bool {
    invoke(0x1EEF0DE8A8245FB6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::NETWORK_CAN_BAIL` — Native ID `0x7B86339EA7F31BBC` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkCanBail`
/// - C++ signature: `int NETWORK_CAN_BAIL()`
#[doc(alias = "NETWORK_CAN_BAIL")]
#[doc(alias = "NetworkCanBail")]
#[inline]
pub fn network_can_bail() -> i32 {
    invoke(0x7B86339EA7F31BBC, |_| {})
}

/// `NETWORK::NETWORK_CHECK_ACCESS_AND_ALERT_IF_FAIL` — Native ID `0x8B21E109D57EED56` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkCheckAccessAndAlertIfFail`
/// - C++ signature: `int NETWORK_CHECK_ACCESS_AND_ALERT_IF_FAIL()`
#[doc(alias = "NETWORK_CHECK_ACCESS_AND_ALERT_IF_FAIL")]
#[doc(alias = "NetworkCheckAccessAndAlertIfFail")]
#[inline]
pub fn network_check_access_and_alert_if_fail() -> i32 {
    invoke(0x8B21E109D57EED56, |_| {})
}

/// `NETWORK::NETWORK_GET_ENTITY_IS_NETWORKED` — Native ID `0xB8623387387D86A6` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkGetEntityIsNetworked`
/// - C++ signature: `int NETWORK_GET_ENTITY_IS_NETWORKED(Entity p0)`
#[doc(alias = "NETWORK_GET_ENTITY_IS_NETWORKED")]
#[doc(alias = "NetworkGetEntityIsNetworked")]
#[inline]
pub fn network_get_entity_is_networked(p0: Entity) -> i32 {
    invoke(0xB8623387387D86A6, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_GET_LOCAL_HANDLE` — Native ID `0x94993271179FAE87` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkGetLocalHandle`
/// - C++ signature: `void NETWORK_GET_LOCAL_HANDLE(Any p0)`
#[doc(alias = "NETWORK_GET_LOCAL_HANDLE")]
#[doc(alias = "NetworkGetLocalHandle")]
#[inline]
pub fn network_get_local_handle(p0: Any) {
    invoke(0x94993271179FAE87, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_GET_PLAYER_FROM_GAMER_HANDLE` — Native ID `0x0A5F5B6231A09763` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkGetPlayerFromGamerHandle`
/// - C++ signature: `int NETWORK_GET_PLAYER_FROM_GAMER_HANDLE(Any p0)`
#[doc(alias = "NETWORK_GET_PLAYER_FROM_GAMER_HANDLE")]
#[doc(alias = "NetworkGetPlayerFromGamerHandle")]
#[inline]
pub fn network_get_player_from_gamer_handle(p0: Any) -> i32 {
    invoke(0x0A5F5B6231A09763, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_GET_PLAYER_INDEX_FROM_PED` — Native ID `0xDA9EFD8793F1D1FE` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkGetPlayerIndexFromPed`
/// - C++ signature: `BOOL NETWORK_GET_PLAYER_INDEX_FROM_PED(Entity p0)`
#[doc(alias = "NETWORK_GET_PLAYER_INDEX_FROM_PED")]
#[doc(alias = "NetworkGetPlayerIndexFromPed")]
#[inline]
pub fn network_get_player_index_from_ped(p0: Entity) -> bool {
    invoke(0xDA9EFD8793F1D1FE, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_GET_THIS_SCRIPT_IS_NETWORK_SCRIPT` — Native ID `0x9616ACA1D6EF9966` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkGetThisScriptIsNetworkScript`
/// - C++ signature: `int NETWORK_GET_THIS_SCRIPT_IS_NETWORK_SCRIPT()`
#[doc(alias = "NETWORK_GET_THIS_SCRIPT_IS_NETWORK_SCRIPT")]
#[doc(alias = "NetworkGetThisScriptIsNetworkScript")]
#[inline]
pub fn network_get_this_script_is_network_script() -> i32 {
    invoke(0x9616ACA1D6EF9966, |_| {})
}

/// `NETWORK::NETWORK_HANDLE_FROM_FRIEND` — Native ID `0x281E882D2BA347E8` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkHandleFromFriend`
/// - C++ signature: `void NETWORK_HANDLE_FROM_FRIEND(int p0, Any p1)`
#[doc(alias = "NETWORK_HANDLE_FROM_FRIEND")]
#[doc(alias = "NetworkHandleFromFriend")]
#[inline]
pub fn network_handle_from_friend(p0: i32, p1: Any) {
    invoke(0x281E882D2BA347E8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::NETWORK_HANDLE_FROM_MEMBER_ID` — Native ID `0x29E1A3B35F02DE41` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkHandleFromMemberId`
/// - C++ signature: `void NETWORK_HANDLE_FROM_MEMBER_ID(Any p0, int p1)`
#[doc(alias = "NETWORK_HANDLE_FROM_MEMBER_ID")]
#[doc(alias = "NetworkHandleFromMemberId")]
#[inline]
pub fn network_handle_from_member_id(p0: Any, p1: i32) {
    invoke(0x29E1A3B35F02DE41, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::NETWORK_HANDLE_FROM_PLAYER` — Native ID `0x938C494CC7714D47` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkHandleFromPlayer`
/// - C++ signature: `void NETWORK_HANDLE_FROM_PLAYER(Any p0, Any p1)`
#[doc(alias = "NETWORK_HANDLE_FROM_PLAYER")]
#[doc(alias = "NetworkHandleFromPlayer")]
#[inline]
pub fn network_handle_from_player(p0: Any, p1: Any) {
    invoke(0x938C494CC7714D47, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::NETWORK_HANDLE_FROM_USER_ID` — Native ID `0x078513A3232AE227` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkHandleFromUserId`
/// - C++ signature: `void NETWORK_HANDLE_FROM_USER_ID(Any p0, int p1)`
#[doc(alias = "NETWORK_HANDLE_FROM_USER_ID")]
#[doc(alias = "NetworkHandleFromUserId")]
#[inline]
pub fn network_handle_from_user_id(p0: Any, p1: i32) {
    invoke(0x078513A3232AE227, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::NETWORK_HASH_FROM_GAMER_HANDLE` — Native ID `0x30D35713A7A8A53C` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkHashFromGamerHandle`
/// - C++ signature: `Hash NETWORK_HASH_FROM_GAMER_HANDLE(Any p0)`
#[doc(alias = "NETWORK_HASH_FROM_GAMER_HANDLE")]
#[doc(alias = "NetworkHashFromGamerHandle")]
#[inline]
pub fn network_hash_from_gamer_handle(p0: Any) -> Hash {
    invoke(0x30D35713A7A8A53C, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_HAS_AGE_RESTRICTIONS` — Native ID `0x766B9DF8ECAC0781` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkHasAgeRestrictions`
/// - C++ signature: `BOOL NETWORK_HAS_AGE_RESTRICTIONS()`
#[doc(alias = "NETWORK_HAS_AGE_RESTRICTIONS")]
#[doc(alias = "NetworkHasAgeRestrictions")]
#[inline]
pub fn network_has_age_restrictions() -> bool {
    invoke(0x766B9DF8ECAC0781, |_| {})
}

/// `NETWORK::NETWORK_HAS_CONTROL_OF_NETWORK_ID` — Native ID `0x1FDEAE79B2C9F8F0` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkHasControlOfNetworkId`
/// - C++ signature: `int NETWORK_HAS_CONTROL_OF_NETWORK_ID(Entity p0)`
#[doc(alias = "NETWORK_HAS_CONTROL_OF_NETWORK_ID")]
#[doc(alias = "NetworkHasControlOfNetworkId")]
#[inline]
pub fn network_has_control_of_network_id(p0: Entity) -> i32 {
    invoke(0x1FDEAE79B2C9F8F0, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_IS_HANDLE_VALID` — Native ID `0xF571BECC908646C4` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkIsHandleValid`
/// - C++ signature: `BOOL NETWORK_IS_HANDLE_VALID(Any p0)`
#[doc(alias = "NETWORK_IS_HANDLE_VALID")]
#[doc(alias = "NetworkIsHandleValid")]
#[inline]
pub fn network_is_handle_valid(p0: Any) -> bool {
    invoke(0xF571BECC908646C4, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_IS_HOST_OF_THIS_SCRIPT` — Native ID `0x19F9E54A7C32665E` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkIsHostOfThisScript`
/// - C++ signature: `int NETWORK_IS_HOST_OF_THIS_SCRIPT()`
#[doc(alias = "NETWORK_IS_HOST_OF_THIS_SCRIPT")]
#[doc(alias = "NetworkIsHostOfThisScript")]
#[inline]
pub fn network_is_host_of_this_script() -> i32 {
    invoke(0x19F9E54A7C32665E, |_| {})
}

/// `NETWORK::NETWORK_IS_PLAYER_ACTIVE` — Native ID `0x968C1ECA47202CF2` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkIsPlayerActive`
/// - C++ signature: `BOOL NETWORK_IS_PLAYER_ACTIVE(int p0)`
#[doc(alias = "NETWORK_IS_PLAYER_ACTIVE")]
#[doc(alias = "NetworkIsPlayerActive")]
#[inline]
pub fn network_is_player_active(p0: i32) -> bool {
    invoke(0x968C1ECA47202CF2, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_IS_PLAYER_A_PARTICIPANT` — Native ID `0x4834287BC35A7093` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkIsPlayerAParticipant`
/// - C++ signature: `BOOL NETWORK_IS_PLAYER_A_PARTICIPANT(int p0)`
#[doc(alias = "NETWORK_IS_PLAYER_A_PARTICIPANT")]
#[doc(alias = "NetworkIsPlayerAParticipant")]
#[inline]
pub fn network_is_player_a_participant(p0: i32) -> bool {
    invoke(0x4834287BC35A7093, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_IS_PLAYER_INDEX_VALID` — Native ID `0xA1256E98DAA5A109` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkIsPlayerIndexValid`
/// - C++ signature: `BOOL NETWORK_IS_PLAYER_INDEX_VALID(int p0)`
#[doc(alias = "NETWORK_IS_PLAYER_INDEX_VALID")]
#[doc(alias = "NetworkIsPlayerIndexValid")]
#[inline]
pub fn network_is_player_index_valid(p0: i32) -> bool {
    invoke(0xA1256E98DAA5A109, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_REQUEST_CONTROL_OF_NETWORK_ID` — Native ID `0xD050042F598F4C99` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkRequestControlOfNetworkId`
/// - C++ signature: `void NETWORK_REQUEST_CONTROL_OF_NETWORK_ID(Entity p0)`
#[doc(alias = "NETWORK_REQUEST_CONTROL_OF_NETWORK_ID")]
#[doc(alias = "NetworkRequestControlOfNetworkId")]
#[inline]
pub fn network_request_control_of_network_id(p0: Entity) {
    invoke(0xD050042F598F4C99, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_RESURRECT_LOCAL_PLAYER` — Native ID `0x557C530415DC3B61` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkResurrectLocalPlayer`
/// - C++ signature: `void NETWORK_RESURRECT_LOCAL_PLAYER(Vector3 p0, float p1, int p2, BOOL p3, Entity p4, BOOL p5)`
#[doc(alias = "NETWORK_RESURRECT_LOCAL_PLAYER")]
#[doc(alias = "NetworkResurrectLocalPlayer")]
#[inline]
pub fn network_resurrect_local_player(p0: Vector3, p1: f32, p2: i32, p3: bool, p4: Entity, p5: bool) {
    invoke(0x557C530415DC3B61, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `NETWORK::NETWORK_SET_SCRIPT_READY_FOR_EVENTS` — Native ID `0xC7A904DF8538ADEF` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkSetScriptReadyForEvents`
/// - C++ signature: `void NETWORK_SET_SCRIPT_READY_FOR_EVENTS(BOOL p0)`
#[doc(alias = "NETWORK_SET_SCRIPT_READY_FOR_EVENTS")]
#[doc(alias = "NetworkSetScriptReadyForEvents")]
#[inline]
pub fn network_set_script_ready_for_events(p0: bool) {
    invoke(0xC7A904DF8538ADEF, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_SPAWN_CONFIG_SET_FLAGS` — Native ID `0xDABC8A2006B5F2A4` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkSpawnConfigSetFlags`
/// - C++ signature: `void NETWORK_SPAWN_CONFIG_SET_FLAGS(int p0)`
#[doc(alias = "NETWORK_SPAWN_CONFIG_SET_FLAGS")]
#[doc(alias = "NetworkSpawnConfigSetFlags")]
#[inline]
pub fn network_spawn_config_set_flags(p0: i32) {
    invoke(0xDABC8A2006B5F2A4, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_SPAWN_CONFIG_SET_GROUND_TO_ROOT_OFFSET` — Native ID `0x0951D0CBA6A88866` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkSpawnConfigSetGroundToRootOffset`
/// - C++ signature: `void NETWORK_SPAWN_CONFIG_SET_GROUND_TO_ROOT_OFFSET(float p0)`
#[doc(alias = "NETWORK_SPAWN_CONFIG_SET_GROUND_TO_ROOT_OFFSET")]
#[doc(alias = "NetworkSpawnConfigSetGroundToRootOffset")]
#[inline]
pub fn network_spawn_config_set_ground_to_root_offset(p0: f32) {
    invoke(0x0951D0CBA6A88866, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_SPAWN_CONFIG_SET_TUNING_FLOAT` — Native ID `0x84673F72F9F7CD90` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkSpawnConfigSetTuningFloat`
/// - C++ signature: `void NETWORK_SPAWN_CONFIG_SET_TUNING_FLOAT(Hash p0, float p1)`
#[doc(alias = "NETWORK_SPAWN_CONFIG_SET_TUNING_FLOAT")]
#[doc(alias = "NetworkSpawnConfigSetTuningFloat")]
#[inline]
pub fn network_spawn_config_set_tuning_float(p0: Hash, p1: f32) {
    invoke(0x84673F72F9F7CD90, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::NETWORK_TRY_ACCESS_TUNABLE_BOOL_HASH` — Native ID `0x5662B4D94D52A2D6` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `NetworkTryAccessTunableBoolHash`
/// - C++ signature: `BOOL NETWORK_TRY_ACCESS_TUNABLE_BOOL_HASH(Hash p0, Hash p1, BOOL p2)`
#[doc(alias = "NETWORK_TRY_ACCESS_TUNABLE_BOOL_HASH")]
#[doc(alias = "NetworkTryAccessTunableBoolHash")]
#[inline]
pub fn network_try_access_tunable_bool_hash(p0: Hash, p1: Hash, p2: bool) -> bool {
    invoke(0x5662B4D94D52A2D6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `NETWORK::NETWORK_TRY_ACCESS_TUNABLE_INT_HASH` — Native ID `0xC98E688B5DA1FF94` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `NetworkTryAccessTunableIntHash`
/// - C++ signature: `int NETWORK_TRY_ACCESS_TUNABLE_INT_HASH(Hash p0, Hash p1, int p2)`
#[doc(alias = "NETWORK_TRY_ACCESS_TUNABLE_INT_HASH")]
#[doc(alias = "NetworkTryAccessTunableIntHash")]
#[inline]
pub fn network_try_access_tunable_int_hash(p0: Hash, p1: Hash, p2: i32) -> i32 {
    invoke(0xC98E688B5DA1FF94, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `NETWORK::NETWORK_UNREGISTER_NETWORKED_ENTITY` — Native ID `0x446FC7298C97197C` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkUnregisterNetworkedEntity`
/// - C++ signature: `void NETWORK_UNREGISTER_NETWORKED_ENTITY(Entity p0)`
#[doc(alias = "NETWORK_UNREGISTER_NETWORKED_ENTITY")]
#[doc(alias = "NetworkUnregisterNetworkedEntity")]
#[inline]
pub fn network_unregister_networked_entity(p0: Entity) {
    invoke(0x446FC7298C97197C, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::NETWORK_USE_LOGARITHMIC_BLENDING_THIS_FRAME` — Native ID `0xBE5AA4907B9D41DC` (`inferred-medium`).
///
/// - FiveM Lua alias: `NetworkUseLogarithmicBlendingThisFrame`
/// - C++ signature: `void NETWORK_USE_LOGARITHMIC_BLENDING_THIS_FRAME(Entity p0)`
#[doc(alias = "NETWORK_USE_LOGARITHMIC_BLENDING_THIS_FRAME")]
#[doc(alias = "NetworkUseLogarithmicBlendingThisFrame")]
#[inline]
pub fn network_use_logarithmic_blending_this_frame(p0: Entity) {
    invoke(0xBE5AA4907B9D41DC, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::RELEASE_ALL_COMMERCE_ITEM_IMAGES` — Native ID `0x5B9DDC114B38F026` (`inferred-medium`).
///
/// - FiveM Lua alias: `ReleaseAllCommerceItemImages`
/// - C++ signature: `void RELEASE_ALL_COMMERCE_ITEM_IMAGES()`
#[doc(alias = "RELEASE_ALL_COMMERCE_ITEM_IMAGES")]
#[doc(alias = "ReleaseAllCommerceItemImages")]
#[inline]
pub fn release_all_commerce_item_images() {
    invoke(0x5B9DDC114B38F026, |_| {})
}

/// `NETWORK::REMOVE_ALL_STICKY_BOMBS_FROM_ENTITY` — Native ID `0x47D536F28EAECA0B` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveAllStickyBombsFromEntity`
/// - C++ signature: `void REMOVE_ALL_STICKY_BOMBS_FROM_ENTITY(Any p0, Any p1)`
#[doc(alias = "REMOVE_ALL_STICKY_BOMBS_FROM_ENTITY")]
#[doc(alias = "RemoveAllStickyBombsFromEntity")]
#[inline]
pub fn remove_all_sticky_bombs_from_entity(p0: Any, p1: Any) {
    invoke(0x47D536F28EAECA0B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::SET_NETWORK_ID_EXISTS_ON_ALL_MACHINES` — Native ID `0x77059C371FA17E57` (`corroborated`).
///
/// - FiveM Lua alias: `SetNetworkIdExistsOnAllMachines`
/// - C++ signature: `void SET_NETWORK_ID_EXISTS_ON_ALL_MACHINES(Entity p0, BOOL p1)`
#[doc(alias = "SET_NETWORK_ID_EXISTS_ON_ALL_MACHINES")]
#[doc(alias = "SetNetworkIdExistsOnAllMachines")]
#[inline]
pub fn set_network_id_exists_on_all_machines(p0: Entity, p1: bool) {
    invoke(0x77059C371FA17E57, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::_0x0434E92F06C192B2` — Native ID `0x0434E92F06C192B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0434E92F06C192B2`
/// - C++ signature: `void _0x0434E92F06C192B2(float p0)`
#[doc(alias = "_0x0434E92F06C192B2")]
#[doc(alias = "N_0x0434E92F06C192B2")]
#[inline]
pub fn _0x0434e92f06c192b2(p0: f32) {
    invoke(0x0434E92F06C192B2, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x075D4E7737AA2C14` — Native ID `0x075D4E7737AA2C14` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x075D4E7737AA2C14`
/// - C++ signature: `void _0x075D4E7737AA2C14()`
#[doc(alias = "_0x075D4E7737AA2C14")]
#[doc(alias = "N_0x075D4E7737AA2C14")]
#[inline]
pub fn _0x075d4e7737aa2c14() {
    invoke(0x075D4E7737AA2C14, |_| {})
}

/// `NETWORK::_0x07B414C1EA578383` — Native ID `0x07B414C1EA578383` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x07B414C1EA578383`
/// - C++ signature: `void _0x07B414C1EA578383(BOOL p0)`
#[doc(alias = "_0x07B414C1EA578383")]
#[doc(alias = "N_0x07B414C1EA578383")]
#[inline]
pub fn _0x07b414c1ea578383(p0: bool) {
    invoke(0x07B414C1EA578383, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x086F87AEE620131E` — Native ID `0x086F87AEE620131E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x086F87AEE620131E`
/// - C++ signature: `void _0x086F87AEE620131E(Any p0)`
#[doc(alias = "_0x086F87AEE620131E")]
#[doc(alias = "N_0x086F87AEE620131E")]
#[inline]
pub fn _0x086f87aee620131e(p0: Any) {
    invoke(0x086F87AEE620131E, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x110CC45544E1373D` — Native ID `0x110CC45544E1373D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x110CC45544E1373D`
/// - C++ signature: `void _0x110CC45544E1373D(Entity p0)`
#[doc(alias = "_0x110CC45544E1373D")]
#[doc(alias = "N_0x110CC45544E1373D")]
#[inline]
pub fn _0x110cc45544e1373d(p0: Entity) {
    invoke(0x110CC45544E1373D, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x12B59CE98E74147F` — Native ID `0x12B59CE98E74147F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x12B59CE98E74147F`
/// - C++ signature: `void _0x12B59CE98E74147F(Any p0)`
#[doc(alias = "_0x12B59CE98E74147F")]
#[doc(alias = "N_0x12B59CE98E74147F")]
#[inline]
pub fn _0x12b59ce98e74147f(p0: Any) {
    invoke(0x12B59CE98E74147F, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x16F673F7EF8D8444` — Native ID `0x16F673F7EF8D8444` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x16F673F7EF8D8444`
/// - C++ signature: `void _0x16F673F7EF8D8444(Any p0, Any p1)`
#[doc(alias = "_0x16F673F7EF8D8444")]
#[doc(alias = "N_0x16F673F7EF8D8444")]
#[inline]
pub fn _0x16f673f7ef8d8444(p0: Any, p1: Any) {
    invoke(0x16F673F7EF8D8444, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::_0x1BBE0783347BF462` — Native ID `0x1BBE0783347BF462` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1BBE0783347BF462`
/// - C++ signature: `BOOL _0x1BBE0783347BF462()`
#[doc(alias = "_0x1BBE0783347BF462")]
#[doc(alias = "N_0x1BBE0783347BF462")]
#[inline]
pub fn _0x1bbe0783347bf462() -> bool {
    invoke(0x1BBE0783347BF462, |_| {})
}

/// `NETWORK::_0x2B84C7B230DC54A4` — Native ID `0x2B84C7B230DC54A4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2B84C7B230DC54A4`
/// - C++ signature: `void _0x2B84C7B230DC54A4(Entity p0)`
#[doc(alias = "_0x2B84C7B230DC54A4")]
#[doc(alias = "N_0x2B84C7B230DC54A4")]
#[inline]
pub fn _0x2b84c7b230dc54a4(p0: Entity) {
    invoke(0x2B84C7B230DC54A4, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x2C2F8EDD73C80E8F` — Native ID `0x2C2F8EDD73C80E8F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2C2F8EDD73C80E8F`
/// - C++ signature: `void _0x2C2F8EDD73C80E8F(float p0)`
#[doc(alias = "_0x2C2F8EDD73C80E8F")]
#[doc(alias = "N_0x2C2F8EDD73C80E8F")]
#[inline]
pub fn _0x2c2f8edd73c80e8f(p0: f32) {
    invoke(0x2C2F8EDD73C80E8F, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x3BCD389ECE902BE9` — Native ID `0x3BCD389ECE902BE9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3BCD389ECE902BE9`
/// - C++ signature: `int _0x3BCD389ECE902BE9()`
#[doc(alias = "_0x3BCD389ECE902BE9")]
#[doc(alias = "N_0x3BCD389ECE902BE9")]
#[inline]
pub fn _0x3bcd389ece902be9() -> i32 {
    invoke(0x3BCD389ECE902BE9, |_| {})
}

/// `NETWORK::_0x3F5312683BF8A426` — Native ID `0x3F5312683BF8A426` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3F5312683BF8A426`
/// - C++ signature: `void _0x3F5312683BF8A426(Any p0, Any p1)`
#[doc(alias = "_0x3F5312683BF8A426")]
#[doc(alias = "N_0x3F5312683BF8A426")]
#[inline]
pub fn _0x3f5312683bf8a426(p0: Any, p1: Any) {
    invoke(0x3F5312683BF8A426, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::_0x528F0329465B2DE0` — Native ID `0x528F0329465B2DE0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x528F0329465B2DE0`
/// - C++ signature: `BOOL _0x528F0329465B2DE0(int p0)`
#[doc(alias = "_0x528F0329465B2DE0")]
#[doc(alias = "N_0x528F0329465B2DE0")]
#[inline]
pub fn _0x528f0329465b2de0(p0: i32) -> bool {
    invoke(0x528F0329465B2DE0, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x5A73D8FC1A9CBB6E` — Native ID `0x5A73D8FC1A9CBB6E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5A73D8FC1A9CBB6E`
/// - C++ signature: `void _0x5A73D8FC1A9CBB6E(float p0)`
#[doc(alias = "_0x5A73D8FC1A9CBB6E")]
#[doc(alias = "N_0x5A73D8FC1A9CBB6E")]
#[inline]
pub fn _0x5a73d8fc1a9cbb6e(p0: f32) {
    invoke(0x5A73D8FC1A9CBB6E, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x5FC24D5E36ADEC2C` — Native ID `0x5FC24D5E36ADEC2C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5FC24D5E36ADEC2C`
/// - C++ signature: `BOOL _0x5FC24D5E36ADEC2C(BOOL p0, Any p1, int p2)`
#[doc(alias = "_0x5FC24D5E36ADEC2C")]
#[doc(alias = "N_0x5FC24D5E36ADEC2C")]
#[inline]
pub fn _0x5fc24d5e36adec2c(p0: bool, p1: Any, p2: i32) -> bool {
    invoke(0x5FC24D5E36ADEC2C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `NETWORK::_0x68F3A3FA45CE9514` — Native ID `0x68F3A3FA45CE9514` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x68F3A3FA45CE9514`
/// - C++ signature: `int _0x68F3A3FA45CE9514()`
#[doc(alias = "_0x68F3A3FA45CE9514")]
#[doc(alias = "N_0x68F3A3FA45CE9514")]
#[inline]
pub fn _0x68f3a3fa45ce9514() -> i32 {
    invoke(0x68F3A3FA45CE9514, |_| {})
}

/// `NETWORK::_0x6C9D7ED984C00D2E` — Native ID `0x6C9D7ED984C00D2E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6C9D7ED984C00D2E`
/// - C++ signature: `void _0x6C9D7ED984C00D2E(int p0)`
#[doc(alias = "_0x6C9D7ED984C00D2E")]
#[doc(alias = "N_0x6C9D7ED984C00D2E")]
#[inline]
pub fn _0x6c9d7ed984c00d2e(p0: i32) {
    invoke(0x6C9D7ED984C00D2E, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x72C7F66A4407ABB9` — Native ID `0x72C7F66A4407ABB9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x72C7F66A4407ABB9`
/// - C++ signature: `int _0x72C7F66A4407ABB9(int p0)`
#[doc(alias = "_0x72C7F66A4407ABB9")]
#[doc(alias = "N_0x72C7F66A4407ABB9")]
#[inline]
pub fn _0x72c7f66a4407abb9(p0: i32) -> i32 {
    invoke(0x72C7F66A4407ABB9, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x7CA254F9DFD62ED1` — Native ID `0x7CA254F9DFD62ED1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7CA254F9DFD62ED1`
/// - C++ signature: `Hash _0x7CA254F9DFD62ED1(Any p0, BOOL p1)`
#[doc(alias = "_0x7CA254F9DFD62ED1")]
#[doc(alias = "N_0x7CA254F9DFD62ED1")]
#[inline]
pub fn _0x7ca254f9dfd62ed1(p0: Any, p1: bool) -> Hash {
    invoke(0x7CA254F9DFD62ED1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::_0x80B8CBB6ACCA7A53` — Native ID `0x80B8CBB6ACCA7A53` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x80B8CBB6ACCA7A53`
/// - C++ signature: `void _0x80B8CBB6ACCA7A53(int p0)`
#[doc(alias = "_0x80B8CBB6ACCA7A53")]
#[doc(alias = "N_0x80B8CBB6ACCA7A53")]
#[inline]
pub fn _0x80b8cbb6acca7a53(p0: i32) {
    invoke(0x80B8CBB6ACCA7A53, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x865ECCD833FB256E` — Native ID `0x865ECCD833FB256E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x865ECCD833FB256E`
/// - C++ signature: `void _0x865ECCD833FB256E(int p0)`
#[doc(alias = "_0x865ECCD833FB256E")]
#[doc(alias = "N_0x865ECCD833FB256E")]
#[inline]
pub fn _0x865eccd833fb256e(p0: i32) {
    invoke(0x865ECCD833FB256E, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x8DA7CBB0391AC350` — Native ID `0x8DA7CBB0391AC350` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8DA7CBB0391AC350`
/// - C++ signature: `int _0x8DA7CBB0391AC350(int p0)`
#[doc(alias = "_0x8DA7CBB0391AC350")]
#[doc(alias = "N_0x8DA7CBB0391AC350")]
#[inline]
pub fn _0x8da7cbb0391ac350(p0: i32) -> i32 {
    invoke(0x8DA7CBB0391AC350, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x948D6884F406F344` — Native ID `0x948D6884F406F344` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x948D6884F406F344`
/// - C++ signature: `void _0x948D6884F406F344()`
#[doc(alias = "_0x948D6884F406F344")]
#[doc(alias = "N_0x948D6884F406F344")]
#[inline]
pub fn _0x948d6884f406f344() {
    invoke(0x948D6884F406F344, |_| {})
}

/// `NETWORK::_0x98DD817C6CDB3EDC` — Native ID `0x98DD817C6CDB3EDC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x98DD817C6CDB3EDC`
/// - C++ signature: `Hash _0x98DD817C6CDB3EDC(int p0)`
#[doc(alias = "_0x98DD817C6CDB3EDC")]
#[doc(alias = "N_0x98DD817C6CDB3EDC")]
#[inline]
pub fn _0x98dd817c6cdb3edc(p0: i32) -> Hash {
    invoke(0x98DD817C6CDB3EDC, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0x9949A125D979426A` — Native ID `0x9949A125D979426A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9949A125D979426A`
/// - C++ signature: `void _0x9949A125D979426A(Vector3 p0)`
#[doc(alias = "_0x9949A125D979426A")]
#[doc(alias = "N_0x9949A125D979426A")]
#[inline]
pub fn _0x9949a125d979426a(p0: Vector3) {
    invoke(0x9949A125D979426A, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0xA080DE528DD57632` — Native ID `0xA080DE528DD57632` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA080DE528DD57632`
/// - C++ signature: `float _0xA080DE528DD57632(Entity p0)`
#[doc(alias = "_0xA080DE528DD57632")]
#[doc(alias = "N_0xA080DE528DD57632")]
#[inline]
pub fn _0xa080de528dd57632(p0: Entity) -> f32 {
    invoke(0xA080DE528DD57632, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0xB156FF787B8057AC` — Native ID `0xB156FF787B8057AC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB156FF787B8057AC`
/// - C++ signature: `void _0xB156FF787B8057AC(Any p0)`
#[doc(alias = "_0xB156FF787B8057AC")]
#[doc(alias = "N_0xB156FF787B8057AC")]
#[inline]
pub fn _0xb156ff787b8057ac(p0: Any) {
    invoke(0xB156FF787B8057AC, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0xB29ADB63B686DF13` — Native ID `0xB29ADB63B686DF13` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB29ADB63B686DF13`
/// - C++ signature: `void _0xB29ADB63B686DF13(int p0, int p1, float p2)`
#[doc(alias = "_0xB29ADB63B686DF13")]
#[doc(alias = "N_0xB29ADB63B686DF13")]
#[inline]
pub fn _0xb29adb63b686df13(p0: i32, p1: i32, p2: f32) {
    invoke(0xB29ADB63B686DF13, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `NETWORK::_0xB84489C0821288C7` — Native ID `0xB84489C0821288C7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB84489C0821288C7`
/// - C++ signature: `void _0xB84489C0821288C7(Any p0, Any p1, Any p2)`
#[doc(alias = "_0xB84489C0821288C7")]
#[doc(alias = "N_0xB84489C0821288C7")]
#[inline]
pub fn _0xb84489c0821288c7(p0: Any, p1: Any, p2: Any) {
    invoke(0xB84489C0821288C7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `NETWORK::_0xC0451B94F722C6BE` — Native ID `0xC0451B94F722C6BE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC0451B94F722C6BE`
/// - C++ signature: `void _0xC0451B94F722C6BE(int p0, int p1)`
#[doc(alias = "_0xC0451B94F722C6BE")]
#[doc(alias = "N_0xC0451B94F722C6BE")]
#[inline]
pub fn _0xc0451b94f722c6be(p0: i32, p1: i32) {
    invoke(0xC0451B94F722C6BE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::_0xC40F157BEC0A6D03` — Native ID `0xC40F157BEC0A6D03` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC40F157BEC0A6D03`
/// - C++ signature: `void _0xC40F157BEC0A6D03(int p0, BOOL p1, float p2, int p3, int p4)`
#[doc(alias = "_0xC40F157BEC0A6D03")]
#[doc(alias = "N_0xC40F157BEC0A6D03")]
#[inline]
pub fn _0xc40f157bec0a6d03(p0: i32, p1: bool, p2: f32, p3: i32, p4: i32) {
    invoke(0xC40F157BEC0A6D03, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `NETWORK::_0xE0ACE4E7BFA22104` — Native ID `0xE0ACE4E7BFA22104` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE0ACE4E7BFA22104`
/// - C++ signature: `void _0xE0ACE4E7BFA22104(int p0, BOOL p1, int p2, int p3)`
#[doc(alias = "_0xE0ACE4E7BFA22104")]
#[doc(alias = "N_0xE0ACE4E7BFA22104")]
#[inline]
pub fn _0xe0ace4e7bfa22104(p0: i32, p1: bool, p2: i32, p3: i32) {
    invoke(0xE0ACE4E7BFA22104, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `NETWORK::_0xE3A87DD4FB9152ED` — Native ID `0xE3A87DD4FB9152ED` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE3A87DD4FB9152ED`
/// - C++ signature: `BOOL _0xE3A87DD4FB9152ED(int p0, Any p1)`
#[doc(alias = "_0xE3A87DD4FB9152ED")]
#[doc(alias = "N_0xE3A87DD4FB9152ED")]
#[inline]
pub fn _0xe3a87dd4fb9152ed(p0: i32, p1: Any) -> bool {
    invoke(0xE3A87DD4FB9152ED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::_0xE469432E8083F500` — Native ID `0xE469432E8083F500` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE469432E8083F500`
/// - C++ signature: `int _0xE469432E8083F500(Any p0, Any p1)`
#[doc(alias = "_0xE469432E8083F500")]
#[doc(alias = "N_0xE469432E8083F500")]
#[inline]
pub fn _0xe469432e8083f500(p0: Any, p1: Any) -> i32 {
    invoke(0xE469432E8083F500, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::_0xE7D5CA98441B87C8` — Native ID `0xE7D5CA98441B87C8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE7D5CA98441B87C8`
/// - C++ signature: `void _0xE7D5CA98441B87C8(float p0)`
#[doc(alias = "_0xE7D5CA98441B87C8")]
#[doc(alias = "N_0xE7D5CA98441B87C8")]
#[inline]
pub fn _0xe7d5ca98441b87c8(p0: f32) {
    invoke(0xE7D5CA98441B87C8, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0xEADE61AC0844F396` — Native ID `0xEADE61AC0844F396` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEADE61AC0844F396`
/// - C++ signature: `BOOL _0xEADE61AC0844F396(int p0)`
#[doc(alias = "_0xEADE61AC0844F396")]
#[doc(alias = "N_0xEADE61AC0844F396")]
#[inline]
pub fn _0xeade61ac0844f396(p0: i32) -> bool {
    invoke(0xEADE61AC0844F396, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_0xF0DFFDE059C1B0FA` — Native ID `0xF0DFFDE059C1B0FA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF0DFFDE059C1B0FA`
/// - C++ signature: `void _0xF0DFFDE059C1B0FA()`
#[doc(alias = "_0xF0DFFDE059C1B0FA")]
#[doc(alias = "N_0xF0DFFDE059C1B0FA")]
#[inline]
pub fn _0xf0dffde059c1b0fa() {
    invoke(0xF0DFFDE059C1B0FA, |_| {})
}

/// `NETWORK::_0xF790D5CA9BC464E8` — Native ID `0xF790D5CA9BC464E8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF790D5CA9BC464E8`
/// - C++ signature: `void _0xF790D5CA9BC464E8(Entity p0, float p1, float p2)`
#[doc(alias = "_0xF790D5CA9BC464E8")]
#[doc(alias = "N_0xF790D5CA9BC464E8")]
#[inline]
pub fn _0xf790d5ca9bc464e8(p0: Entity, p1: f32, p2: f32) {
    invoke(0xF790D5CA9BC464E8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `NETWORK::_0xF97551FBB528A0AE` — Native ID `0xF97551FBB528A0AE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF97551FBB528A0AE`
/// - C++ signature: `BOOL _0xF97551FBB528A0AE(int p0, Any p1)`
#[doc(alias = "_0xF97551FBB528A0AE")]
#[doc(alias = "N_0xF97551FBB528A0AE")]
#[inline]
pub fn _0xf97551fbb528a0ae(p0: i32, p1: Any) -> bool {
    invoke(0xF97551FBB528A0AE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `NETWORK::_0xFABC43C22287F902` — Native ID `0xFABC43C22287F902` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFABC43C22287F902`
/// - C++ signature: `int _0xFABC43C22287F902()`
#[doc(alias = "_0xFABC43C22287F902")]
#[doc(alias = "N_0xFABC43C22287F902")]
#[inline]
pub fn _0xfabc43c22287f902() -> i32 {
    invoke(0xFABC43C22287F902, |_| {})
}

/// `NETWORK::_0xFCD1F30D09AB4611` — Native ID `0xFCD1F30D09AB4611` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFCD1F30D09AB4611`
/// - C++ signature: `void _0xFCD1F30D09AB4611(int p0, int p1, Any p2)`
#[doc(alias = "_0xFCD1F30D09AB4611")]
#[doc(alias = "N_0xFCD1F30D09AB4611")]
#[inline]
pub fn _0xfcd1f30d09ab4611(p0: i32, p1: i32, p2: Any) {
    invoke(0xFCD1F30D09AB4611, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `NETWORK::_NETWORK_GET_PLAYER_OWNER_OF_NETWORK_ID` — Native ID `0xBC36A7C1593F878B` (`guide`).
///
/// - FiveM Lua alias: `_NetworkGetPlayerOwnerOfNetworkId`
/// - C++ signature: `int _NETWORK_GET_PLAYER_OWNER_OF_NETWORK_ID(Entity p0)`
#[doc(alias = "_NETWORK_GET_PLAYER_OWNER_OF_NETWORK_ID")]
#[doc(alias = "_NetworkGetPlayerOwnerOfNetworkId")]
#[inline]
pub fn _network_get_player_owner_of_network_id(p0: Entity) -> i32 {
    invoke(0xBC36A7C1593F878B, |args| {
        push_arg(args, &p0);
    })
}

/// `NETWORK::_NETWORK_RESURRECT_LOCAL_PLAYER_2` — Native ID `0x38A1A230BEAB4827` (`guide`).
///
/// - FiveM Lua alias: `_NetworkResurrectLocalPlayer2`
/// - C++ signature: `void _NETWORK_RESURRECT_LOCAL_PLAYER_2(Any p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11)`
#[doc(alias = "_NETWORK_RESURRECT_LOCAL_PLAYER_2")]
#[doc(alias = "_NetworkResurrectLocalPlayer2")]
#[inline]
pub fn _network_resurrect_local_player_2(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any) {
    invoke(0x38A1A230BEAB4827, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
        push_arg(args, &p7);
        push_arg(args, &p8);
        push_arg(args, &p9);
        push_arg(args, &p10);
        push_arg(args, &p11);
    })
}

/// `NETWORK::_NETWORK_SPAWN_CONFIG_SET_LEVEL_WATER_DEPTH` — Native ID `0x6EEFBF06423398E4` (`guide`).
///
/// - FiveM Lua alias: `_NetworkSpawnConfigSetLevelWaterDepth`
/// - C++ signature: `void _NETWORK_SPAWN_CONFIG_SET_LEVEL_WATER_DEPTH(int p0)`
#[doc(alias = "_NETWORK_SPAWN_CONFIG_SET_LEVEL_WATER_DEPTH")]
#[doc(alias = "_NetworkSpawnConfigSetLevelWaterDepth")]
#[inline]
pub fn _network_spawn_config_set_level_water_depth(p0: i32) {
    invoke(0x6EEFBF06423398E4, |args| {
        push_arg(args, &p0);
    })
}
