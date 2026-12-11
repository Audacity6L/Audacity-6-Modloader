//! GTA VI `PLAYER` native functions (482 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `PLAYER::CLEAR_PLAYER_WANTED_LEVEL` — Native ID `0x6D738559B1B46693` (`verified-medium`).
///
/// - FiveM Lua alias: `ClearPlayerWantedLevel`
/// - C++ signature: `void CLEAR_PLAYER_WANTED_LEVEL(Entity p0)`
#[doc(alias = "CLEAR_PLAYER_WANTED_LEVEL")]
#[doc(alias = "ClearPlayerWantedLevel")]
#[inline]
pub fn clear_player_wanted_level(p0: Entity) {
    invoke(0x6D738559B1B46693, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::DISABLE_PLAYER_FIRING` — Native ID `0x2A060376D68F6D60` (`corroborated`).
///
/// - FiveM Lua alias: `DisablePlayerFiring`
/// - C++ signature: `void DISABLE_PLAYER_FIRING(Any p0, BOOL p1)`
#[doc(alias = "DISABLE_PLAYER_FIRING")]
#[doc(alias = "DisablePlayerFiring")]
#[inline]
pub fn disable_player_firing(p0: Any, p1: bool) {
    invoke(0x2A060376D68F6D60, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::GET_DISCOVERABLE_NAME_HASH_AND_TYPE_FOR_ENTITY` — Native ID `0xC4007492FEC69C85` (`corroborated`).
///
/// - FiveM Lua alias: `GetDiscoverableNameHashAndTypeForEntity`
/// - C++ signature: `Hash GET_DISCOVERABLE_NAME_HASH_AND_TYPE_FOR_ENTITY(Entity p0, Any p1)`
#[doc(alias = "GET_DISCOVERABLE_NAME_HASH_AND_TYPE_FOR_ENTITY")]
#[doc(alias = "GetDiscoverableNameHashAndTypeForEntity")]
#[inline]
pub fn get_discoverable_name_hash_and_type_for_entity(p0: Entity, p1: Any) -> Hash {
    invoke(0xC4007492FEC69C85, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::GET_ENTITY_PLAYER_IS_FREE_AIMING_AT` — Native ID `0xF47CF152597E83EE` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityPlayerIsFreeAimingAt`
/// - C++ signature: `BOOL GET_ENTITY_PLAYER_IS_FREE_AIMING_AT(int p0, Any p1)`
#[doc(alias = "GET_ENTITY_PLAYER_IS_FREE_AIMING_AT")]
#[doc(alias = "GetEntityPlayerIsFreeAimingAt")]
#[inline]
pub fn get_entity_player_is_free_aiming_at(p0: i32, p1: Any) -> bool {
    invoke(0xF47CF152597E83EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::GET_MAX_WANTED_LEVEL` — Native ID `0x1D4867B52FB3052E` (`corroborated`).
///
/// - FiveM Lua alias: `GetMaxWantedLevel`
/// - C++ signature: `int GET_MAX_WANTED_LEVEL()`
#[doc(alias = "GET_MAX_WANTED_LEVEL")]
#[doc(alias = "GetMaxWantedLevel")]
#[inline]
pub fn get_max_wanted_level() -> i32 {
    invoke(0x1D4867B52FB3052E, |_| {})
}

/// `PLAYER::GET_PLAYERS_LAST_VEHICLE` — Native ID `0xF4F4E615D069188D` (`verified-medium`).
///
/// - FiveM Lua alias: `GetPlayersLastVehicle`
/// - C++ signature: `Entity GET_PLAYERS_LAST_VEHICLE()`
#[doc(alias = "GET_PLAYERS_LAST_VEHICLE")]
#[doc(alias = "GetPlayersLastVehicle")]
#[inline]
pub fn get_players_last_vehicle() -> Entity {
    invoke(0xF4F4E615D069188D, |_| {})
}

/// `PLAYER::GET_PLAYER_INDEX` — Native ID `0x26A8372BB81C7A4F` (`corroborated`).
///
/// - FiveM Lua alias: `GetPlayerIndex`
/// - C++ signature: `int GET_PLAYER_INDEX()`
#[doc(alias = "GET_PLAYER_INDEX")]
#[doc(alias = "GetPlayerIndex")]
#[inline]
pub fn get_player_index() -> i32 {
    invoke(0x26A8372BB81C7A4F, |_| {})
}

/// `PLAYER::GET_PLAYER_INTERACTION_TARGET_ENTITY` — Native ID `0x3CD0DB1EC11E0857` (`corroborated`).
///
/// - FiveM Lua alias: `GetPlayerInteractionTargetEntity`
/// - C++ signature: `BOOL GET_PLAYER_INTERACTION_TARGET_ENTITY(int p0, Any p1, BOOL p2, BOOL p3)`
#[doc(alias = "GET_PLAYER_INTERACTION_TARGET_ENTITY")]
#[doc(alias = "GetPlayerInteractionTargetEntity")]
#[inline]
pub fn get_player_interaction_target_entity(p0: i32, p1: Any, p2: bool, p3: bool) -> bool {
    invoke(0x3CD0DB1EC11E0857, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::GET_PLAYER_PED` — Native ID `0x2DFE46C8D8A0DAA1` (`corroborated`).
///
/// - FiveM Lua alias: `GetPlayerPed`
/// - C++ signature: `Entity GET_PLAYER_PED(int p0)`
#[doc(alias = "GET_PLAYER_PED")]
#[doc(alias = "GetPlayerPed")]
#[inline]
pub fn get_player_ped(p0: i32) -> Entity {
    invoke(0x2DFE46C8D8A0DAA1, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::GET_PLAYER_TARGET_ENTITY` — Native ID `0x6637598F5199C222` (`corroborated`).
///
/// - FiveM Lua alias: `GetPlayerTargetEntity`
/// - C++ signature: `BOOL GET_PLAYER_TARGET_ENTITY(int p0, Any p1)`
#[doc(alias = "GET_PLAYER_TARGET_ENTITY")]
#[doc(alias = "GetPlayerTargetEntity")]
#[inline]
pub fn get_player_target_entity(p0: i32, p1: Any) -> bool {
    invoke(0x6637598F5199C222, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::GET_PLAYER_WANTED_LEVEL` — Native ID `0xF6740262543ACD06` (`verified-medium`).
///
/// - FiveM Lua alias: `GetPlayerWantedLevel`
/// - C++ signature: `int GET_PLAYER_WANTED_LEVEL(Entity p0)`
#[doc(alias = "GET_PLAYER_WANTED_LEVEL")]
#[doc(alias = "GetPlayerWantedLevel")]
#[inline]
pub fn get_player_wanted_level(p0: Entity) -> i32 {
    invoke(0xF6740262543ACD06, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::GET_WANTED_LEVEL_THRESHOLD` — Native ID `0x708270F8E4E5C4CA` (`corroborated`).
///
/// - FiveM Lua alias: `GetWantedLevelThreshold`
/// - C++ signature: `int GET_WANTED_LEVEL_THRESHOLD(int p0)`
#[doc(alias = "GET_WANTED_LEVEL_THRESHOLD")]
#[doc(alias = "GetWantedLevelThreshold")]
#[inline]
pub fn get_wanted_level_threshold(p0: i32) -> i32 {
    invoke(0x708270F8E4E5C4CA, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::GIVE_PLAYER_RAGDOLL_CONTROL` — Native ID `0xC10B2518DEDEC47C` (`inferred-medium`).
///
/// - FiveM Lua alias: `GivePlayerRagdollControl`
/// - C++ signature: `void GIVE_PLAYER_RAGDOLL_CONTROL(Entity p0, BOOL p1)`
#[doc(alias = "GIVE_PLAYER_RAGDOLL_CONTROL")]
#[doc(alias = "GivePlayerRagdollControl")]
#[inline]
pub fn give_player_ragdoll_control(p0: Entity, p1: bool) {
    invoke(0xC10B2518DEDEC47C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::IS_PLAYER_BEING_ARRESTED` — Native ID `0x9C3A7C8B37E7C516` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsPlayerBeingArrested`
/// - C++ signature: `BOOL IS_PLAYER_BEING_ARRESTED(Entity p0, BOOL p1)`
#[doc(alias = "IS_PLAYER_BEING_ARRESTED")]
#[doc(alias = "IsPlayerBeingArrested")]
#[inline]
pub fn is_player_being_arrested(p0: Entity, p1: bool) -> bool {
    invoke(0x9C3A7C8B37E7C516, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::IS_PLAYER_BEING_ARRESTED_C7F3` — Native ID `0xC7F3EAEFAB7558ED` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsPlayerBeingArrestedC7f3`
/// - C++ signature: `BOOL IS_PLAYER_BEING_ARRESTED_C7F3()`
#[doc(alias = "IS_PLAYER_BEING_ARRESTED_C7F3")]
#[doc(alias = "IsPlayerBeingArrestedC7f3")]
#[inline]
pub fn is_player_being_arrested_c7f3() -> bool {
    invoke(0xC7F3EAEFAB7558ED, |_| {})
}

/// `PLAYER::IS_PLAYER_DEAD` — Native ID `0x98670C68D163C034` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerDead`
/// - C++ signature: `BOOL IS_PLAYER_DEAD(int p0)`
#[doc(alias = "IS_PLAYER_DEAD")]
#[doc(alias = "IsPlayerDead")]
#[inline]
pub fn is_player_dead(p0: i32) -> bool {
    invoke(0x98670C68D163C034, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::IS_PLAYER_FREE_AIMING` — Native ID `0xB41E31626C906982` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerFreeAiming`
/// - C++ signature: `BOOL IS_PLAYER_FREE_AIMING(int p0)`
#[doc(alias = "IS_PLAYER_FREE_AIMING")]
#[doc(alias = "IsPlayerFreeAiming")]
#[inline]
pub fn is_player_free_aiming(p0: i32) -> bool {
    invoke(0xB41E31626C906982, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::IS_PLAYER_FREE_AIMING_AT_ENTITY` — Native ID `0x978EC2DA73983EE3` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerFreeAimingAtEntity`
/// - C++ signature: `BOOL IS_PLAYER_FREE_AIMING_AT_ENTITY(int p0, Entity p1)`
#[doc(alias = "IS_PLAYER_FREE_AIMING_AT_ENTITY")]
#[doc(alias = "IsPlayerFreeAimingAtEntity")]
#[inline]
pub fn is_player_free_aiming_at_entity(p0: i32, p1: Entity) -> bool {
    invoke(0x978EC2DA73983EE3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::IS_PLAYER_ONLINE` — Native ID `0xBD224F14ACBC17C1` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsPlayerOnline`
/// - C++ signature: `BOOL IS_PLAYER_ONLINE()`
#[doc(alias = "IS_PLAYER_ONLINE")]
#[doc(alias = "IsPlayerOnline")]
#[inline]
pub fn is_player_online() -> bool {
    invoke(0xBD224F14ACBC17C1, |_| {})
}

/// `PLAYER::IS_PLAYER_PLAYING` — Native ID `0x93551A734004CA67` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerPlaying`
/// - C++ signature: `BOOL IS_PLAYER_PLAYING(int p0)`
#[doc(alias = "IS_PLAYER_PLAYING")]
#[doc(alias = "IsPlayerPlaying")]
#[inline]
pub fn is_player_playing(p0: i32) -> bool {
    invoke(0x93551A734004CA67, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::IS_PLAYER_TARGETTING_ANYTHING` — Native ID `0xF06CA07CB9FA3991` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerTargettingAnything`
/// - C++ signature: `BOOL IS_PLAYER_TARGETTING_ANYTHING(int p0)`
#[doc(alias = "IS_PLAYER_TARGETTING_ANYTHING")]
#[doc(alias = "IsPlayerTargettingAnything")]
#[inline]
pub fn is_player_targetting_anything(p0: i32) -> bool {
    invoke(0xF06CA07CB9FA3991, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::IS_PLAYER_TARGETTING_ENTITY` — Native ID `0xE9977585D8076023` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerTargettingEntity`
/// - C++ signature: `BOOL IS_PLAYER_TARGETTING_ENTITY(int p0, Entity p1, BOOL p2)`
#[doc(alias = "IS_PLAYER_TARGETTING_ENTITY")]
#[doc(alias = "IsPlayerTargettingEntity")]
#[inline]
pub fn is_player_targetting_entity(p0: i32, p1: Entity, p2: bool) -> bool {
    invoke(0xE9977585D8076023, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::IS_PLAYER_TELEPORT_ACTIVE` — Native ID `0x787C014AF7A11514` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerTeleportActive`
/// - C++ signature: `BOOL IS_PLAYER_TELEPORT_ACTIVE()`
#[doc(alias = "IS_PLAYER_TELEPORT_ACTIVE")]
#[doc(alias = "IsPlayerTeleportActive")]
#[inline]
pub fn is_player_teleport_active() -> bool {
    invoke(0x787C014AF7A11514, |_| {})
}

/// `PLAYER::IS_PLAYER_WANTED_LEVEL_GREATER` — Native ID `0xDBCDB3C91E3F52B3` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerWantedLevelGreater`
/// - C++ signature: `BOOL IS_PLAYER_WANTED_LEVEL_GREATER(Entity p0, int p1)`
#[doc(alias = "IS_PLAYER_WANTED_LEVEL_GREATER")]
#[doc(alias = "IsPlayerWantedLevelGreater")]
#[inline]
pub fn is_player_wanted_level_greater(p0: Entity, p1: i32) -> bool {
    invoke(0xDBCDB3C91E3F52B3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::IS_SPECIAL_ABILITY_ACTIVE` — Native ID `0x82569A0F4E9DDC34` (`corroborated`).
///
/// - FiveM Lua alias: `IsSpecialAbilityActive`
/// - C++ signature: `BOOL IS_SPECIAL_ABILITY_ACTIVE(Entity p0, int p1)`
#[doc(alias = "IS_SPECIAL_ABILITY_ACTIVE")]
#[doc(alias = "IsSpecialAbilityActive")]
#[inline]
pub fn is_special_ability_active(p0: Entity, p1: i32) -> bool {
    invoke(0x82569A0F4E9DDC34, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::IS_SPECIAL_ABILITY_ENABLED` — Native ID `0xA062B76B21937A68` (`corroborated`).
///
/// - FiveM Lua alias: `IsSpecialAbilityEnabled`
/// - C++ signature: `BOOL IS_SPECIAL_ABILITY_ENABLED(Entity p0, int p1)`
#[doc(alias = "IS_SPECIAL_ABILITY_ENABLED")]
#[doc(alias = "IsSpecialAbilityEnabled")]
#[inline]
pub fn is_special_ability_enabled(p0: Entity, p1: i32) -> bool {
    invoke(0xA062B76B21937A68, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::PLAYER_PED_ID` — Native ID `0x6471F11FF69D8A77` (`verified-medium`).
///
/// - FiveM Lua alias: `PlayerPedId`
/// - C++ signature: `Entity PLAYER_PED_ID()`
#[doc(alias = "PLAYER_PED_ID")]
#[doc(alias = "PlayerPedId")]
#[inline]
pub fn player_ped_id() -> Entity {
    invoke(0x6471F11FF69D8A77, |_| {})
}

/// `PLAYER::REMOVE_SCRIPT_FIRE_POSITION` — Native ID `0x35DECF1A3B15507B` (`inferred-medium`).
///
/// - FiveM Lua alias: `RemoveScriptFirePosition`
/// - C++ signature: `void REMOVE_SCRIPT_FIRE_POSITION()`
#[doc(alias = "REMOVE_SCRIPT_FIRE_POSITION")]
#[doc(alias = "RemoveScriptFirePosition")]
#[inline]
pub fn remove_script_fire_position() {
    invoke(0x35DECF1A3B15507B, |_| {})
}

/// `PLAYER::REPORT_CRIME` — Native ID `0xF787567009FC7988` (`corroborated`).
///
/// - FiveM Lua alias: `ReportCrime`
/// - C++ signature: `void REPORT_CRIME(int p0)`
#[doc(alias = "REPORT_CRIME")]
#[doc(alias = "ReportCrime")]
#[inline]
pub fn report_crime(p0: i32) {
    invoke(0xF787567009FC7988, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::REPORT_POLICE_SPOTTED_PLAYER` — Native ID `0x05963394343308C0` (`corroborated`).
///
/// - FiveM Lua alias: `ReportPoliceSpottedPlayer`
/// - C++ signature: `void REPORT_POLICE_SPOTTED_PLAYER(Entity p0, int p1)`
#[doc(alias = "REPORT_POLICE_SPOTTED_PLAYER")]
#[doc(alias = "ReportPoliceSpottedPlayer")]
#[inline]
pub fn report_police_spotted_player(p0: Entity, p1: i32) {
    invoke(0x05963394343308C0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::RESET_PLAYER_ARREST_STATE` — Native ID `0x3CE0E8AFED6E86CE` (`corroborated`).
///
/// - FiveM Lua alias: `ResetPlayerArrestState`
/// - C++ signature: `void RESET_PLAYER_ARREST_STATE(Entity p0)`
#[doc(alias = "RESET_PLAYER_ARREST_STATE")]
#[doc(alias = "ResetPlayerArrestState")]
#[inline]
pub fn reset_player_arrest_state(p0: Entity) {
    invoke(0x3CE0E8AFED6E86CE, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::RESET_PLAYER_INPUT_GAIT` — Native ID `0x4D8B7D649E5D1135` (`corroborated`).
///
/// - FiveM Lua alias: `ResetPlayerInputGait`
/// - C++ signature: `void RESET_PLAYER_INPUT_GAIT(int p0)`
#[doc(alias = "RESET_PLAYER_INPUT_GAIT")]
#[doc(alias = "ResetPlayerInputGait")]
#[inline]
pub fn reset_player_input_gait(p0: i32) {
    invoke(0x4D8B7D649E5D1135, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::RESET_WANTED_LEVEL_DIFFICULTY` — Native ID `0x7174F351F9D2EB0E` (`corroborated`).
///
/// - FiveM Lua alias: `ResetWantedLevelDifficulty`
/// - C++ signature: `void RESET_WANTED_LEVEL_DIFFICULTY(Entity p0)`
#[doc(alias = "RESET_WANTED_LEVEL_DIFFICULTY")]
#[doc(alias = "ResetWantedLevelDifficulty")]
#[inline]
pub fn reset_wanted_level_difficulty(p0: Entity) {
    invoke(0x7174F351F9D2EB0E, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::SET_AIR_DRAG_MULTIPLIER_FOR_PLAYERS_VEHICLE` — Native ID `0x17B625E9A259AFF0` (`corroborated`).
///
/// - FiveM Lua alias: `SetAirDragMultiplierForPlayersVehicle`
/// - C++ signature: `void SET_AIR_DRAG_MULTIPLIER_FOR_PLAYERS_VEHICLE(int p0, float p1)`
#[doc(alias = "SET_AIR_DRAG_MULTIPLIER_FOR_PLAYERS_VEHICLE")]
#[doc(alias = "SetAirDragMultiplierForPlayersVehicle")]
#[inline]
pub fn set_air_drag_multiplier_for_players_vehicle(p0: i32, p1: f32) {
    invoke(0x17B625E9A259AFF0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::SET_ALL_NEUTRAL_RANDOM_PEDS_FLEE_THIS_FRAME` — Native ID `0x8192C08DE98AD255` (`corroborated`).
///
/// - FiveM Lua alias: `SetAllNeutralRandomPedsFleeThisFrame`
/// - C++ signature: `void SET_ALL_NEUTRAL_RANDOM_PEDS_FLEE_THIS_FRAME(Entity p0)`
#[doc(alias = "SET_ALL_NEUTRAL_RANDOM_PEDS_FLEE_THIS_FRAME")]
#[doc(alias = "SetAllNeutralRandomPedsFleeThisFrame")]
#[inline]
pub fn set_all_neutral_random_peds_flee_this_frame(p0: Entity) {
    invoke(0x8192C08DE98AD255, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME` — Native ID `0xD0E214F52A3E6759` (`corroborated`).
///
/// - FiveM Lua alias: `SetAllRandomPedsFleeThisFrame`
/// - C++ signature: `void SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME(Entity p0)`
#[doc(alias = "SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME")]
#[doc(alias = "SetAllRandomPedsFleeThisFrame")]
#[inline]
pub fn set_all_random_peds_flee_this_frame(p0: Entity) {
    invoke(0xD0E214F52A3E6759, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::SET_DISABLE_AMBIENT_MELEE_MOVE` — Native ID `0xE34DDDDEB5DCE9F9` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetDisableAmbientMeleeMove`
/// - C++ signature: `void SET_DISABLE_AMBIENT_MELEE_MOVE(Entity p0, BOOL p1)`
#[doc(alias = "SET_DISABLE_AMBIENT_MELEE_MOVE")]
#[doc(alias = "SetDisableAmbientMeleeMove")]
#[inline]
pub fn set_disable_ambient_melee_move(p0: Entity, p1: bool) {
    invoke(0xE34DDDDEB5DCE9F9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::SET_EVERYONE_IGNORE_PLAYER` — Native ID `0x76DA47ADCB9CF589` (`corroborated`).
///
/// - FiveM Lua alias: `SetEveryoneIgnorePlayer`
/// - C++ signature: `void SET_EVERYONE_IGNORE_PLAYER(Entity p0, BOOL p1)`
#[doc(alias = "SET_EVERYONE_IGNORE_PLAYER")]
#[doc(alias = "SetEveryoneIgnorePlayer")]
#[inline]
pub fn set_everyone_ignore_player(p0: Entity, p1: bool) {
    invoke(0x76DA47ADCB9CF589, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::SET_MAX_WANTED_LEVEL` — Native ID `0x11DC91E6D75B42D3` (`verified-high`).
///
/// - FiveM Lua alias: `SetMaxWantedLevel`
/// - C++ signature: `void SET_MAX_WANTED_LEVEL(int p0)`
#[doc(alias = "SET_MAX_WANTED_LEVEL")]
#[doc(alias = "SetMaxWantedLevel")]
#[inline]
pub fn set_max_wanted_level(p0: i32) {
    invoke(0x11DC91E6D75B42D3, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::SET_PLAYER_FORCED_AIM` — Native ID `0x514D02F02A033E99` (`corroborated`).
///
/// - FiveM Lua alias: `SetPlayerForcedAim`
/// - C++ signature: `void SET_PLAYER_FORCED_AIM(int p0, BOOL p1, Entity p2, int p3, BOOL p4, BOOL p5)`
#[doc(alias = "SET_PLAYER_FORCED_AIM")]
#[doc(alias = "SetPlayerForcedAim")]
#[inline]
pub fn set_player_forced_aim(p0: i32, p1: bool, p2: Entity, p3: i32, p4: bool, p5: bool) {
    invoke(0x514D02F02A033E99, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PLAYER::SET_PLAYER_HEALTH_RECHARGE_MULTIPLIER` — Native ID `0x14308F2177663DBB` (`corroborated`).
///
/// - FiveM Lua alias: `SetPlayerHealthRechargeMultiplier`
/// - C++ signature: `void SET_PLAYER_HEALTH_RECHARGE_MULTIPLIER(int p0, float p1)`
#[doc(alias = "SET_PLAYER_HEALTH_RECHARGE_MULTIPLIER")]
#[doc(alias = "SetPlayerHealthRechargeMultiplier")]
#[inline]
pub fn set_player_health_recharge_multiplier(p0: i32, p1: f32) {
    invoke(0x14308F2177663DBB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::SET_PLAYER_MODEL` — Native ID `0x895CEAF912BFC7FF` (`corroborated`).
///
/// - FiveM Lua alias: `SetPlayerModel`
/// - C++ signature: `void SET_PLAYER_MODEL(int p0, Hash p1, BOOL p2)`
#[doc(alias = "SET_PLAYER_MODEL")]
#[doc(alias = "SetPlayerModel")]
#[inline]
pub fn set_player_model(p0: i32, p1: Hash, p2: bool) {
    invoke(0x895CEAF912BFC7FF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::SET_PLAYER_SIMULATE_AIMING` — Native ID `0x7E33202D1FBB8210` (`corroborated`).
///
/// - FiveM Lua alias: `SetPlayerSimulateAiming`
/// - C++ signature: `void SET_PLAYER_SIMULATE_AIMING(int p0, BOOL p1)`
#[doc(alias = "SET_PLAYER_SIMULATE_AIMING")]
#[doc(alias = "SetPlayerSimulateAiming")]
#[inline]
pub fn set_player_simulate_aiming(p0: i32, p1: bool) {
    invoke(0x7E33202D1FBB8210, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::SET_PLAYER_TARGETING_MODE` — Native ID `0xBFE18CFD29956BE0` (`corroborated`).
///
/// - FiveM Lua alias: `SetPlayerTargetingMode`
/// - C++ signature: `void SET_PLAYER_TARGETING_MODE(int p0, BOOL p1)`
#[doc(alias = "SET_PLAYER_TARGETING_MODE")]
#[doc(alias = "SetPlayerTargetingMode")]
#[inline]
pub fn set_player_targeting_mode(p0: i32, p1: bool) {
    invoke(0xBFE18CFD29956BE0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::SET_POLICE_IGNORE_PLAYER` — Native ID `0x3CDC5451252F7504` (`inferred-high`).
///
/// - FiveM Lua alias: `SetPoliceIgnorePlayer`
/// - C++ signature: `void SET_POLICE_IGNORE_PLAYER(Entity p0, BOOL p1)`
#[doc(alias = "SET_POLICE_IGNORE_PLAYER")]
#[doc(alias = "SetPoliceIgnorePlayer")]
#[inline]
pub fn set_police_ignore_player(p0: Entity, p1: bool) {
    invoke(0x3CDC5451252F7504, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::SET_WANTED_LEVEL_DIFFICULTY` — Native ID `0x6A7ECA88BD1256CE` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetWantedLevelDifficulty`
/// - C++ signature: `void SET_WANTED_LEVEL_DIFFICULTY(Entity p0, float p1)`
#[doc(alias = "SET_WANTED_LEVEL_DIFFICULTY")]
#[doc(alias = "SetWantedLevelDifficulty")]
#[inline]
pub fn set_wanted_level_difficulty(p0: Entity, p1: f32) {
    invoke(0x6A7ECA88BD1256CE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::SIMULATE_PLAYER_INPUT_GAIT` — Native ID `0xBDD3BCAA05F3F9C3` (`corroborated`).
///
/// - FiveM Lua alias: `SimulatePlayerInputGait`
/// - C++ signature: `void SIMULATE_PLAYER_INPUT_GAIT(int p0, float p1, int p2, float p3, BOOL p4, BOOL p5)`
#[doc(alias = "SIMULATE_PLAYER_INPUT_GAIT")]
#[doc(alias = "SimulatePlayerInputGait")]
#[inline]
pub fn simulate_player_input_gait(p0: i32, p1: f32, p2: i32, p3: f32, p4: bool, p5: bool) {
    invoke(0xBDD3BCAA05F3F9C3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PLAYER::START_PLAYER_TELEPORT` — Native ID `0xA12259A42077DD3A` (`corroborated`).
///
/// - FiveM Lua alias: `StartPlayerTeleport`
/// - C++ signature: `void START_PLAYER_TELEPORT(int p0, Vector3 p1, float p2, BOOL p3, BOOL p4, BOOL p5, BOOL p6, BOOL p7, BOOL p8)`
#[doc(alias = "START_PLAYER_TELEPORT")]
#[doc(alias = "StartPlayerTeleport")]
#[inline]
pub fn start_player_teleport(p0: i32, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: bool, p6: bool, p7: bool, p8: bool) {
    invoke(0xA12259A42077DD3A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
        push_arg(args, &p7);
        push_arg(args, &p8);
    })
}

/// `PLAYER::STOP_PLAYER_TELEPORT` — Native ID `0xB99FE417F7A7479E` (`corroborated`).
///
/// - FiveM Lua alias: `StopPlayerTeleport`
/// - C++ signature: `void STOP_PLAYER_TELEPORT()`
#[doc(alias = "STOP_PLAYER_TELEPORT")]
#[doc(alias = "StopPlayerTeleport")]
#[inline]
pub fn stop_player_teleport() {
    invoke(0xB99FE417F7A7479E, |_| {})
}

/// `PLAYER::SUPPRESS_CRIME_THIS_FRAME` — Native ID `0x2A828C7687AE881B` (`corroborated`).
///
/// - FiveM Lua alias: `SuppressCrimeThisFrame`
/// - C++ signature: `void SUPPRESS_CRIME_THIS_FRAME(Entity p0, Hash p1, int p2, int p3, int p4)`
#[doc(alias = "SUPPRESS_CRIME_THIS_FRAME")]
#[doc(alias = "SuppressCrimeThisFrame")]
#[inline]
pub fn suppress_crime_this_frame(p0: Entity, p1: Hash, p2: i32, p3: i32, p4: i32) {
    invoke(0x2A828C7687AE881B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::UPDATE_PLAYER_TELEPORT` — Native ID `0x8D34043E3C6231B9` (`corroborated`).
///
/// - FiveM Lua alias: `UpdatePlayerTeleport`
/// - C++ signature: `BOOL UPDATE_PLAYER_TELEPORT(int p0, BOOL p1)`
#[doc(alias = "UPDATE_PLAYER_TELEPORT")]
#[doc(alias = "UpdatePlayerTeleport")]
#[inline]
pub fn update_player_teleport(p0: i32, p1: bool) -> bool {
    invoke(0x8D34043E3C6231B9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::VI_CHARGE_SPECIAL_ABILITY` — Native ID `0x8C63A2329E25363C` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViChargeSpecialAbility`
/// - C++ signature: `void VI_CHARGE_SPECIAL_ABILITY(Entity p0, int p1, float p2, BOOL p3, BOOL p4)`
#[doc(alias = "VI_CHARGE_SPECIAL_ABILITY")]
#[doc(alias = "ViChargeSpecialAbility")]
#[inline]
pub fn vi_charge_special_ability(p0: Entity, p1: i32, p2: f32, p3: bool, p4: bool) {
    invoke(0x8C63A2329E25363C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::VI_FILL_PLAYER_SPECIAL_ABILITY_PART` — Native ID `0xFBAEC2554BC03245` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViFillPlayerSpecialAbilityPart`
/// - C++ signature: `void VI_FILL_PLAYER_SPECIAL_ABILITY_PART(Entity p0, int p1, int p2)`
#[doc(alias = "VI_FILL_PLAYER_SPECIAL_ABILITY_PART")]
#[doc(alias = "ViFillPlayerSpecialAbilityPart")]
#[inline]
pub fn vi_fill_player_special_ability_part(p0: Entity, p1: i32, p2: i32) {
    invoke(0xFBAEC2554BC03245, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::VI_GET_PLAYERS_LAST_VEHICLE_B` — Native ID `0x4696A1E656B0C1F5` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetPlayersLastVehicleB`
/// - C++ signature: `Entity VI_GET_PLAYERS_LAST_VEHICLE_B()`
#[doc(alias = "VI_GET_PLAYERS_LAST_VEHICLE_B")]
#[doc(alias = "ViGetPlayersLastVehicleB")]
#[inline]
pub fn vi_get_players_last_vehicle_b() -> Entity {
    invoke(0x4696A1E656B0C1F5, |_| {})
}

/// `PLAYER::VI_GET_PLAYER_CHARACTER_HASH` — Native ID `0x6BB683FC651CCE47` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetPlayerCharacterHash`
/// - C++ signature: `int VI_GET_PLAYER_CHARACTER_HASH(int p0)`
#[doc(alias = "VI_GET_PLAYER_CHARACTER_HASH")]
#[doc(alias = "ViGetPlayerCharacterHash")]
#[inline]
pub fn vi_get_player_character_hash(p0: i32) -> i32 {
    invoke(0x6BB683FC651CCE47, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::VI_GET_PLAYER_SPECIAL_ABILITY_AMOUNT` — Native ID `0xCB46515410D66217` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViGetPlayerSpecialAbilityAmount`
/// - C++ signature: `float VI_GET_PLAYER_SPECIAL_ABILITY_AMOUNT(Entity p0, int p1)`
#[doc(alias = "VI_GET_PLAYER_SPECIAL_ABILITY_AMOUNT")]
#[doc(alias = "ViGetPlayerSpecialAbilityAmount")]
#[inline]
pub fn vi_get_player_special_ability_amount(p0: Entity, p1: i32) -> f32 {
    invoke(0xCB46515410D66217, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::VI_GET_SECONDARY_PLAYER_PED` — Native ID `0xDA47D31E9BE29968` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetSecondaryPlayerPed`
/// - C++ signature: `Entity VI_GET_SECONDARY_PLAYER_PED()`
#[doc(alias = "VI_GET_SECONDARY_PLAYER_PED")]
#[doc(alias = "ViGetSecondaryPlayerPed")]
#[inline]
pub fn vi_get_secondary_player_ped() -> Entity {
    invoke(0xDA47D31E9BE29968, |_| {})
}

/// `PLAYER::VI_RAISE_PLAYER_WANTED_LEVEL` — Native ID `0x88C97E5E37D82C5F` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViRaisePlayerWantedLevel`
/// - C++ signature: `void VI_RAISE_PLAYER_WANTED_LEVEL(Entity p0, int p1)`
#[doc(alias = "VI_RAISE_PLAYER_WANTED_LEVEL")]
#[doc(alias = "ViRaisePlayerWantedLevel")]
#[inline]
pub fn vi_raise_player_wanted_level(p0: Entity, p1: i32) {
    invoke(0x88C97E5E37D82C5F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::VI_RESET_PLAYER_SPECIAL_ABILITY` — Native ID `0x5C6F8422C801AE63` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViResetPlayerSpecialAbility`
/// - C++ signature: `void VI_RESET_PLAYER_SPECIAL_ABILITY(Entity p0, int p1)`
#[doc(alias = "VI_RESET_PLAYER_SPECIAL_ABILITY")]
#[doc(alias = "ViResetPlayerSpecialAbility")]
#[inline]
pub fn vi_reset_player_special_ability(p0: Entity, p1: i32) {
    invoke(0x5C6F8422C801AE63, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x00F6E2618E1D85F7` — Native ID `0x00F6E2618E1D85F7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x00F6E2618E1D85F7`
/// - C++ signature: `void _0x00F6E2618E1D85F7(int p0)`
#[doc(alias = "_0x00F6E2618E1D85F7")]
#[doc(alias = "N_0x00F6E2618E1D85F7")]
#[inline]
pub fn _0x00f6e2618e1d85f7(p0: i32) {
    invoke(0x00F6E2618E1D85F7, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x0250A25D02FF11AC` — Native ID `0x0250A25D02FF11AC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0250A25D02FF11AC`
/// - C++ signature: `BOOL _0x0250A25D02FF11AC()`
#[doc(alias = "_0x0250A25D02FF11AC")]
#[doc(alias = "N_0x0250A25D02FF11AC")]
#[inline]
pub fn _0x0250a25d02ff11ac() -> bool {
    invoke(0x0250A25D02FF11AC, |_| {})
}

/// `PLAYER::_0x0272DACEE5EA99AD` — Native ID `0x0272DACEE5EA99AD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0272DACEE5EA99AD`
/// - C++ signature: `BOOL _0x0272DACEE5EA99AD(int p0, Any p1)`
#[doc(alias = "_0x0272DACEE5EA99AD")]
#[doc(alias = "N_0x0272DACEE5EA99AD")]
#[inline]
pub fn _0x0272dacee5ea99ad(p0: i32, p1: Any) -> bool {
    invoke(0x0272DACEE5EA99AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x0321DB0FF7E8A7FE` — Native ID `0x0321DB0FF7E8A7FE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0321DB0FF7E8A7FE`
/// - C++ signature: `void _0x0321DB0FF7E8A7FE(int p0, int p1)`
#[doc(alias = "_0x0321DB0FF7E8A7FE")]
#[doc(alias = "N_0x0321DB0FF7E8A7FE")]
#[inline]
pub fn _0x0321db0ff7e8a7fe(p0: i32, p1: i32) {
    invoke(0x0321DB0FF7E8A7FE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x05A8BB5E53B65B80` — Native ID `0x05A8BB5E53B65B80` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x05A8BB5E53B65B80`
/// - C++ signature: `void _0x05A8BB5E53B65B80(int p0)`
#[doc(alias = "_0x05A8BB5E53B65B80")]
#[doc(alias = "N_0x05A8BB5E53B65B80")]
#[inline]
pub fn _0x05a8bb5e53b65b80(p0: i32) {
    invoke(0x05A8BB5E53B65B80, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x079CC8ACD422F8FD` — Native ID `0x079CC8ACD422F8FD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x079CC8ACD422F8FD`
/// - C++ signature: `int _0x079CC8ACD422F8FD()`
#[doc(alias = "_0x079CC8ACD422F8FD")]
#[doc(alias = "N_0x079CC8ACD422F8FD")]
#[inline]
pub fn _0x079cc8acd422f8fd() -> i32 {
    invoke(0x079CC8ACD422F8FD, |_| {})
}

/// `PLAYER::_0x07A98578D6B1A671` — Native ID `0x07A98578D6B1A671` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x07A98578D6B1A671`
/// - C++ signature: `BOOL _0x07A98578D6B1A671(int p0)`
#[doc(alias = "_0x07A98578D6B1A671")]
#[doc(alias = "N_0x07A98578D6B1A671")]
#[inline]
pub fn _0x07a98578d6b1a671(p0: i32) -> bool {
    invoke(0x07A98578D6B1A671, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x0872A3BC859C70FC` — Native ID `0x0872A3BC859C70FC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0872A3BC859C70FC`
/// - C++ signature: `BOOL _0x0872A3BC859C70FC(int p0, int p1, Any p2)`
#[doc(alias = "_0x0872A3BC859C70FC")]
#[doc(alias = "N_0x0872A3BC859C70FC")]
#[inline]
pub fn _0x0872a3bc859c70fc(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x0872A3BC859C70FC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x095E71ED26659C90` — Native ID `0x095E71ED26659C90` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x095E71ED26659C90`
/// - C++ signature: `void _0x095E71ED26659C90(int p0, int p1)`
#[doc(alias = "_0x095E71ED26659C90")]
#[doc(alias = "N_0x095E71ED26659C90")]
#[inline]
pub fn _0x095e71ed26659c90(p0: i32, p1: i32) {
    invoke(0x095E71ED26659C90, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x0BEF45D465F8523F` — Native ID `0x0BEF45D465F8523F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0BEF45D465F8523F`
/// - C++ signature: `void _0x0BEF45D465F8523F(Vector3 p0, float p1)`
#[doc(alias = "_0x0BEF45D465F8523F")]
#[doc(alias = "N_0x0BEF45D465F8523F")]
#[inline]
pub fn _0x0bef45d465f8523f(p0: Vector3, p1: f32) {
    invoke(0x0BEF45D465F8523F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x0C6D702E1CFE82CE` — Native ID `0x0C6D702E1CFE82CE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0C6D702E1CFE82CE`
/// - C++ signature: `BOOL _0x0C6D702E1CFE82CE(Any p0)`
#[doc(alias = "_0x0C6D702E1CFE82CE")]
#[doc(alias = "N_0x0C6D702E1CFE82CE")]
#[inline]
pub fn _0x0c6d702e1cfe82ce(p0: Any) -> bool {
    invoke(0x0C6D702E1CFE82CE, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x0CC0B6F6B3F609C7` — Native ID `0x0CC0B6F6B3F609C7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0CC0B6F6B3F609C7`
/// - C++ signature: `void _0x0CC0B6F6B3F609C7(int p0, int p1)`
#[doc(alias = "_0x0CC0B6F6B3F609C7")]
#[doc(alias = "N_0x0CC0B6F6B3F609C7")]
#[inline]
pub fn _0x0cc0b6f6b3f609c7(p0: i32, p1: i32) {
    invoke(0x0CC0B6F6B3F609C7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x0CF3C62C507E765A` — Native ID `0x0CF3C62C507E765A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0CF3C62C507E765A`
/// - C++ signature: `void _0x0CF3C62C507E765A(BOOL p0, int p1)`
#[doc(alias = "_0x0CF3C62C507E765A")]
#[doc(alias = "N_0x0CF3C62C507E765A")]
#[inline]
pub fn _0x0cf3c62c507e765a(p0: bool, p1: i32) {
    invoke(0x0CF3C62C507E765A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x0D705C30D6E46F42` — Native ID `0x0D705C30D6E46F42` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0D705C30D6E46F42`
/// - C++ signature: `Any _0x0D705C30D6E46F42(Entity p0, int p1, Any p2, int p3)`
#[doc(alias = "_0x0D705C30D6E46F42")]
#[doc(alias = "N_0x0D705C30D6E46F42")]
#[inline]
pub fn _0x0d705c30d6e46f42(p0: Entity, p1: i32, p2: Any, p3: i32) -> Any {
    invoke(0x0D705C30D6E46F42, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x0E602F844822A017` — Native ID `0x0E602F844822A017` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0E602F844822A017`
/// - C++ signature: `Hash _0x0E602F844822A017(Any p0)`
#[doc(alias = "_0x0E602F844822A017")]
#[doc(alias = "N_0x0E602F844822A017")]
#[inline]
pub fn _0x0e602f844822a017(p0: Any) -> Hash {
    invoke(0x0E602F844822A017, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x0F47A25C1177B3F4` — Native ID `0x0F47A25C1177B3F4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0F47A25C1177B3F4`
/// - C++ signature: `void _0x0F47A25C1177B3F4(Any p0)`
#[doc(alias = "_0x0F47A25C1177B3F4")]
#[doc(alias = "N_0x0F47A25C1177B3F4")]
#[inline]
pub fn _0x0f47a25c1177b3f4(p0: Any) {
    invoke(0x0F47A25C1177B3F4, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x0F8559501E73048A` — Native ID `0x0F8559501E73048A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0F8559501E73048A`
/// - C++ signature: `void _0x0F8559501E73048A(int p0, int p1)`
#[doc(alias = "_0x0F8559501E73048A")]
#[doc(alias = "N_0x0F8559501E73048A")]
#[inline]
pub fn _0x0f8559501e73048a(p0: i32, p1: i32) {
    invoke(0x0F8559501E73048A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x10117A64433BD4FA` — Native ID `0x10117A64433BD4FA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x10117A64433BD4FA`
/// - C++ signature: `BOOL _0x10117A64433BD4FA(Vector3 p0, int p1, Any p2)`
#[doc(alias = "_0x10117A64433BD4FA")]
#[doc(alias = "N_0x10117A64433BD4FA")]
#[inline]
pub fn _0x10117a64433bd4fa(p0: Vector3, p1: i32, p2: Any) -> bool {
    invoke(0x10117A64433BD4FA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x1042FF45EADB37E1` — Native ID `0x1042FF45EADB37E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1042FF45EADB37E1`
/// - C++ signature: `Hash _0x1042FF45EADB37E1()`
#[doc(alias = "_0x1042FF45EADB37E1")]
#[doc(alias = "N_0x1042FF45EADB37E1")]
#[inline]
pub fn _0x1042ff45eadb37e1() -> Hash {
    invoke(0x1042FF45EADB37E1, |_| {})
}

/// `PLAYER::_0x105DBD64EA6217F7` — Native ID `0x105DBD64EA6217F7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x105DBD64EA6217F7`
/// - C++ signature: `void _0x105DBD64EA6217F7(Entity p0)`
#[doc(alias = "_0x105DBD64EA6217F7")]
#[doc(alias = "N_0x105DBD64EA6217F7")]
#[inline]
pub fn _0x105dbd64ea6217f7(p0: Entity) {
    invoke(0x105DBD64EA6217F7, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x11826210DD9800F0` — Native ID `0x11826210DD9800F0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x11826210DD9800F0`
/// - C++ signature: `BOOL _0x11826210DD9800F0()`
#[doc(alias = "_0x11826210DD9800F0")]
#[doc(alias = "N_0x11826210DD9800F0")]
#[inline]
pub fn _0x11826210dd9800f0() -> bool {
    invoke(0x11826210DD9800F0, |_| {})
}

/// `PLAYER::_0x11FC6C41BCF22916` — Native ID `0x11FC6C41BCF22916` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x11FC6C41BCF22916`
/// - C++ signature: `Hash _0x11FC6C41BCF22916(Any p0)`
#[doc(alias = "_0x11FC6C41BCF22916")]
#[doc(alias = "N_0x11FC6C41BCF22916")]
#[inline]
pub fn _0x11fc6c41bcf22916(p0: Any) -> Hash {
    invoke(0x11FC6C41BCF22916, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x120682EEA28614CE` — Native ID `0x120682EEA28614CE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x120682EEA28614CE`
/// - C++ signature: `void _0x120682EEA28614CE(Any p0)`
#[doc(alias = "_0x120682EEA28614CE")]
#[doc(alias = "N_0x120682EEA28614CE")]
#[inline]
pub fn _0x120682eea28614ce(p0: Any) {
    invoke(0x120682EEA28614CE, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x127634E91716C1A1` — Native ID `0x127634E91716C1A1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x127634E91716C1A1`
/// - C++ signature: `BOOL _0x127634E91716C1A1(int p0, BOOL p1)`
#[doc(alias = "_0x127634E91716C1A1")]
#[doc(alias = "N_0x127634E91716C1A1")]
#[inline]
pub fn _0x127634e91716c1a1(p0: i32, p1: bool) -> bool {
    invoke(0x127634E91716C1A1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x1347937AA833A71A` — Native ID `0x1347937AA833A71A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1347937AA833A71A`
/// - C++ signature: `void _0x1347937AA833A71A(int p0, Vector3 p1, Entity p2, BOOL p3, int p4, float p5, Vector3 p6)`
#[doc(alias = "_0x1347937AA833A71A")]
#[doc(alias = "N_0x1347937AA833A71A")]
#[inline]
pub fn _0x1347937aa833a71a(p0: i32, p1: Vector3, p2: Entity, p3: bool, p4: i32, p5: f32, p6: Vector3) {
    invoke(0x1347937AA833A71A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `PLAYER::_0x1398B9B9FEC0649D` — Native ID `0x1398B9B9FEC0649D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1398B9B9FEC0649D`
/// - C++ signature: `void _0x1398B9B9FEC0649D(int p0, Any p1)`
#[doc(alias = "_0x1398B9B9FEC0649D")]
#[doc(alias = "N_0x1398B9B9FEC0649D")]
#[inline]
pub fn _0x1398b9b9fec0649d(p0: i32, p1: Any) {
    invoke(0x1398B9B9FEC0649D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x15233839FD942F2F` — Native ID `0x15233839FD942F2F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x15233839FD942F2F`
/// - C++ signature: `void _0x15233839FD942F2F(int p0, BOOL p1)`
#[doc(alias = "_0x15233839FD942F2F")]
#[doc(alias = "N_0x15233839FD942F2F")]
#[inline]
pub fn _0x15233839fd942f2f(p0: i32, p1: bool) {
    invoke(0x15233839FD942F2F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x1686F04F5757B0FB` — Native ID `0x1686F04F5757B0FB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1686F04F5757B0FB`
/// - C++ signature: `int _0x1686F04F5757B0FB()`
#[doc(alias = "_0x1686F04F5757B0FB")]
#[doc(alias = "N_0x1686F04F5757B0FB")]
#[inline]
pub fn _0x1686f04f5757b0fb() -> i32 {
    invoke(0x1686F04F5757B0FB, |_| {})
}

/// `PLAYER::_0x16C336425232BA14` — Native ID `0x16C336425232BA14` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x16C336425232BA14`
/// - C++ signature: `BOOL _0x16C336425232BA14(Any p0)`
#[doc(alias = "_0x16C336425232BA14")]
#[doc(alias = "N_0x16C336425232BA14")]
#[inline]
pub fn _0x16c336425232ba14(p0: Any) -> bool {
    invoke(0x16C336425232BA14, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x16CA1E254AE061BD` — Native ID `0x16CA1E254AE061BD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x16CA1E254AE061BD`
/// - C++ signature: `void _0x16CA1E254AE061BD(int p0, float p1)`
#[doc(alias = "_0x16CA1E254AE061BD")]
#[doc(alias = "N_0x16CA1E254AE061BD")]
#[inline]
pub fn _0x16ca1e254ae061bd(p0: i32, p1: f32) {
    invoke(0x16CA1E254AE061BD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x19029EC4DFC9512D` — Native ID `0x19029EC4DFC9512D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x19029EC4DFC9512D`
/// - C++ signature: `void _0x19029EC4DFC9512D(int p0, Hash p1)`
#[doc(alias = "_0x19029EC4DFC9512D")]
#[doc(alias = "N_0x19029EC4DFC9512D")]
#[inline]
pub fn _0x19029ec4dfc9512d(p0: i32, p1: Hash) {
    invoke(0x19029EC4DFC9512D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x1932244C80CF42D2` — Native ID `0x1932244C80CF42D2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1932244C80CF42D2`
/// - C++ signature: `void _0x1932244C80CF42D2(int p0, Any p1, int p2, int p3)`
#[doc(alias = "_0x1932244C80CF42D2")]
#[doc(alias = "N_0x1932244C80CF42D2")]
#[inline]
pub fn _0x1932244c80cf42d2(p0: i32, p1: Any, p2: i32, p3: i32) {
    invoke(0x1932244C80CF42D2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x19FD7C058006B8CD` — Native ID `0x19FD7C058006B8CD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x19FD7C058006B8CD`
/// - C++ signature: `void _0x19FD7C058006B8CD(int p0, Any p1)`
#[doc(alias = "_0x19FD7C058006B8CD")]
#[doc(alias = "N_0x19FD7C058006B8CD")]
#[inline]
pub fn _0x19fd7c058006b8cd(p0: i32, p1: Any) {
    invoke(0x19FD7C058006B8CD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x1A909A105245CF7D` — Native ID `0x1A909A105245CF7D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1A909A105245CF7D`
/// - C++ signature: `void _0x1A909A105245CF7D(Entity p0, int p1)`
#[doc(alias = "_0x1A909A105245CF7D")]
#[doc(alias = "N_0x1A909A105245CF7D")]
#[inline]
pub fn _0x1a909a105245cf7d(p0: Entity, p1: i32) {
    invoke(0x1A909A105245CF7D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x1AD78A0216DC5A93` — Native ID `0x1AD78A0216DC5A93` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1AD78A0216DC5A93`
/// - C++ signature: `int _0x1AD78A0216DC5A93(int p0)`
#[doc(alias = "_0x1AD78A0216DC5A93")]
#[doc(alias = "N_0x1AD78A0216DC5A93")]
#[inline]
pub fn _0x1ad78a0216dc5a93(p0: i32) -> i32 {
    invoke(0x1AD78A0216DC5A93, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x1B4FFB599E891ED5` — Native ID `0x1B4FFB599E891ED5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1B4FFB599E891ED5`
/// - C++ signature: `void _0x1B4FFB599E891ED5(int p0, int p1, Any p2)`
#[doc(alias = "_0x1B4FFB599E891ED5")]
#[doc(alias = "N_0x1B4FFB599E891ED5")]
#[inline]
pub fn _0x1b4ffb599e891ed5(p0: i32, p1: i32, p2: Any) {
    invoke(0x1B4FFB599E891ED5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x1BEBB141206D576B` — Native ID `0x1BEBB141206D576B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1BEBB141206D576B`
/// - C++ signature: `void _0x1BEBB141206D576B(int p0, int p1)`
#[doc(alias = "_0x1BEBB141206D576B")]
#[doc(alias = "N_0x1BEBB141206D576B")]
#[inline]
pub fn _0x1bebb141206d576b(p0: i32, p1: i32) {
    invoke(0x1BEBB141206D576B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x1D3E605C8C266E8F` — Native ID `0x1D3E605C8C266E8F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1D3E605C8C266E8F`
/// - C++ signature: `BOOL _0x1D3E605C8C266E8F(int p0, Any p1)`
#[doc(alias = "_0x1D3E605C8C266E8F")]
#[doc(alias = "N_0x1D3E605C8C266E8F")]
#[inline]
pub fn _0x1d3e605c8c266e8f(p0: i32, p1: Any) -> bool {
    invoke(0x1D3E605C8C266E8F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x1E2183CFA8476A5B` — Native ID `0x1E2183CFA8476A5B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1E2183CFA8476A5B`
/// - C++ signature: `void _0x1E2183CFA8476A5B(int p0)`
#[doc(alias = "_0x1E2183CFA8476A5B")]
#[doc(alias = "N_0x1E2183CFA8476A5B")]
#[inline]
pub fn _0x1e2183cfa8476a5b(p0: i32) {
    invoke(0x1E2183CFA8476A5B, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x1F8E421B2B0BE4E2` — Native ID `0x1F8E421B2B0BE4E2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1F8E421B2B0BE4E2`
/// - C++ signature: `void _0x1F8E421B2B0BE4E2(int p0)`
#[doc(alias = "_0x1F8E421B2B0BE4E2")]
#[doc(alias = "N_0x1F8E421B2B0BE4E2")]
#[inline]
pub fn _0x1f8e421b2b0be4e2(p0: i32) {
    invoke(0x1F8E421B2B0BE4E2, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x1F92EB6E86D71533` — Native ID `0x1F92EB6E86D71533` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1F92EB6E86D71533`
/// - C++ signature: `BOOL _0x1F92EB6E86D71533(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0x1F92EB6E86D71533")]
#[doc(alias = "N_0x1F92EB6E86D71533")]
#[inline]
pub fn _0x1f92eb6e86d71533(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0x1F92EB6E86D71533, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x1FA587E85DE97A2A` — Native ID `0x1FA587E85DE97A2A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1FA587E85DE97A2A`
/// - C++ signature: `void _0x1FA587E85DE97A2A(Entity p0, BOOL p1)`
#[doc(alias = "_0x1FA587E85DE97A2A")]
#[doc(alias = "N_0x1FA587E85DE97A2A")]
#[inline]
pub fn _0x1fa587e85de97a2a(p0: Entity, p1: bool) {
    invoke(0x1FA587E85DE97A2A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x2082B2A2816D154D` — Native ID `0x2082B2A2816D154D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2082B2A2816D154D`
/// - C++ signature: `BOOL _0x2082B2A2816D154D(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0x2082B2A2816D154D")]
#[doc(alias = "N_0x2082B2A2816D154D")]
#[inline]
pub fn _0x2082b2a2816d154d(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0x2082B2A2816D154D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x21568C7116B0B85B` — Native ID `0x21568C7116B0B85B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x21568C7116B0B85B`
/// - C++ signature: `void _0x21568C7116B0B85B(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x21568C7116B0B85B")]
#[doc(alias = "N_0x21568C7116B0B85B")]
#[inline]
pub fn _0x21568c7116b0b85b(p0: Entity, p1: bool, p2: bool) {
    invoke(0x21568C7116B0B85B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x23B6603D00ED49EC` — Native ID `0x23B6603D00ED49EC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x23B6603D00ED49EC`
/// - C++ signature: `void _0x23B6603D00ED49EC(Any p0)`
#[doc(alias = "_0x23B6603D00ED49EC")]
#[doc(alias = "N_0x23B6603D00ED49EC")]
#[inline]
pub fn _0x23b6603d00ed49ec(p0: Any) {
    invoke(0x23B6603D00ED49EC, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x255C369E30953857` — Native ID `0x255C369E30953857` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x255C369E30953857`
/// - C++ signature: `void _0x255C369E30953857(int p0, Vector3 p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x255C369E30953857")]
#[doc(alias = "N_0x255C369E30953857")]
#[inline]
pub fn _0x255c369e30953857(p0: i32, p1: Vector3, p2: bool, p3: bool) {
    invoke(0x255C369E30953857, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x28C9D763666638E0` — Native ID `0x28C9D763666638E0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x28C9D763666638E0`
/// - C++ signature: `BOOL _0x28C9D763666638E0(int p0)`
#[doc(alias = "_0x28C9D763666638E0")]
#[doc(alias = "N_0x28C9D763666638E0")]
#[inline]
pub fn _0x28c9d763666638e0(p0: i32) -> bool {
    invoke(0x28C9D763666638E0, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x2914A92283CD0C67` — Native ID `0x2914A92283CD0C67` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2914A92283CD0C67`
/// - C++ signature: `int _0x2914A92283CD0C67(int p0)`
#[doc(alias = "_0x2914A92283CD0C67")]
#[doc(alias = "N_0x2914A92283CD0C67")]
#[inline]
pub fn _0x2914a92283cd0c67(p0: i32) -> i32 {
    invoke(0x2914A92283CD0C67, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x2A5FB5EBF1CD7145` — Native ID `0x2A5FB5EBF1CD7145` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2A5FB5EBF1CD7145`
/// - C++ signature: `void _0x2A5FB5EBF1CD7145(int p0)`
#[doc(alias = "_0x2A5FB5EBF1CD7145")]
#[doc(alias = "N_0x2A5FB5EBF1CD7145")]
#[inline]
pub fn _0x2a5fb5ebf1cd7145(p0: i32) {
    invoke(0x2A5FB5EBF1CD7145, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x2B0F9CBA8D1367CD` — Native ID `0x2B0F9CBA8D1367CD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2B0F9CBA8D1367CD`
/// - C++ signature: `int _0x2B0F9CBA8D1367CD(Any p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, Any p13, Any p14, Any p15, Any p16, Any p17, Any p18, Any p19, Any p20, int p21)`
#[doc(alias = "_0x2B0F9CBA8D1367CD")]
#[doc(alias = "N_0x2B0F9CBA8D1367CD")]
#[inline]
pub fn _0x2b0f9cba8d1367cd(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: Any, p14: Any, p15: Any, p16: Any, p17: Any, p18: Any, p19: Any, p20: Any, p21: i32) -> i32 {
    invoke(0x2B0F9CBA8D1367CD, |args| {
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
        push_arg(args, &p12);
        push_arg(args, &p13);
        push_arg(args, &p14);
        push_arg(args, &p15);
        push_arg(args, &p16);
        push_arg(args, &p17);
        push_arg(args, &p18);
        push_arg(args, &p19);
        push_arg(args, &p20);
        push_arg(args, &p21);
    })
}

/// `PLAYER::_0x2B97DF47AF6EA711` — Native ID `0x2B97DF47AF6EA711` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2B97DF47AF6EA711`
/// - C++ signature: `BOOL _0x2B97DF47AF6EA711()`
#[doc(alias = "_0x2B97DF47AF6EA711")]
#[doc(alias = "N_0x2B97DF47AF6EA711")]
#[inline]
pub fn _0x2b97df47af6ea711() -> bool {
    invoke(0x2B97DF47AF6EA711, |_| {})
}

/// `PLAYER::_0x2BE0C75F0255927C` — Native ID `0x2BE0C75F0255927C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2BE0C75F0255927C`
/// - C++ signature: `void _0x2BE0C75F0255927C(int p0)`
#[doc(alias = "_0x2BE0C75F0255927C")]
#[doc(alias = "N_0x2BE0C75F0255927C")]
#[inline]
pub fn _0x2be0c75f0255927c(p0: i32) {
    invoke(0x2BE0C75F0255927C, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x2C9D74213EE6EBC6` — Native ID `0x2C9D74213EE6EBC6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2C9D74213EE6EBC6`
/// - C++ signature: `Hash _0x2C9D74213EE6EBC6(Any p0)`
#[doc(alias = "_0x2C9D74213EE6EBC6")]
#[doc(alias = "N_0x2C9D74213EE6EBC6")]
#[inline]
pub fn _0x2c9d74213ee6ebc6(p0: Any) -> Hash {
    invoke(0x2C9D74213EE6EBC6, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x2DE77B7763A8DBB0` — Native ID `0x2DE77B7763A8DBB0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2DE77B7763A8DBB0`
/// - C++ signature: `void _0x2DE77B7763A8DBB0(Entity p0, int p1, float p2)`
#[doc(alias = "_0x2DE77B7763A8DBB0")]
#[doc(alias = "N_0x2DE77B7763A8DBB0")]
#[inline]
pub fn _0x2de77b7763a8dbb0(p0: Entity, p1: i32, p2: f32) {
    invoke(0x2DE77B7763A8DBB0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x2DF725BF818561D3` — Native ID `0x2DF725BF818561D3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2DF725BF818561D3`
/// - C++ signature: `void _0x2DF725BF818561D3(int p0, int p1, int p2, int p3)`
#[doc(alias = "_0x2DF725BF818561D3")]
#[doc(alias = "N_0x2DF725BF818561D3")]
#[inline]
pub fn _0x2df725bf818561d3(p0: i32, p1: i32, p2: i32, p3: i32) {
    invoke(0x2DF725BF818561D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x30C8ED8D2018A988` — Native ID `0x30C8ED8D2018A988` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x30C8ED8D2018A988`
/// - C++ signature: `void _0x30C8ED8D2018A988(int p0, float p1)`
#[doc(alias = "_0x30C8ED8D2018A988")]
#[doc(alias = "N_0x30C8ED8D2018A988")]
#[inline]
pub fn _0x30c8ed8d2018a988(p0: i32, p1: f32) {
    invoke(0x30C8ED8D2018A988, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x30E8571B2AD85E6A` — Native ID `0x30E8571B2AD85E6A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x30E8571B2AD85E6A`
/// - C++ signature: `void _0x30E8571B2AD85E6A(Entity p0, float p1, float p2)`
#[doc(alias = "_0x30E8571B2AD85E6A")]
#[doc(alias = "N_0x30E8571B2AD85E6A")]
#[inline]
pub fn _0x30e8571b2ad85e6a(p0: Entity, p1: f32, p2: f32) {
    invoke(0x30E8571B2AD85E6A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x310E70095B7F69CA` — Native ID `0x310E70095B7F69CA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x310E70095B7F69CA`
/// - C++ signature: `Entity _0x310E70095B7F69CA(int p0, int p1)`
#[doc(alias = "_0x310E70095B7F69CA")]
#[doc(alias = "N_0x310E70095B7F69CA")]
#[inline]
pub fn _0x310e70095b7f69ca(p0: i32, p1: i32) -> Entity {
    invoke(0x310E70095B7F69CA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x317FC19343F91A7B` — Native ID `0x317FC19343F91A7B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x317FC19343F91A7B`
/// - C++ signature: `BOOL _0x317FC19343F91A7B(Entity p0)`
#[doc(alias = "_0x317FC19343F91A7B")]
#[doc(alias = "N_0x317FC19343F91A7B")]
#[inline]
pub fn _0x317fc19343f91a7b(p0: Entity) -> bool {
    invoke(0x317FC19343F91A7B, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x31E7474CF5A25DAC` — Native ID `0x31E7474CF5A25DAC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x31E7474CF5A25DAC`
/// - C++ signature: `float _0x31E7474CF5A25DAC(int p0)`
#[doc(alias = "_0x31E7474CF5A25DAC")]
#[doc(alias = "N_0x31E7474CF5A25DAC")]
#[inline]
pub fn _0x31e7474cf5a25dac(p0: i32) -> f32 {
    invoke(0x31E7474CF5A25DAC, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x33C12DA87A6E1196` — Native ID `0x33C12DA87A6E1196` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x33C12DA87A6E1196`
/// - C++ signature: `void _0x33C12DA87A6E1196(int p0, BOOL p1)`
#[doc(alias = "_0x33C12DA87A6E1196")]
#[doc(alias = "N_0x33C12DA87A6E1196")]
#[inline]
pub fn _0x33c12da87a6e1196(p0: i32, p1: bool) {
    invoke(0x33C12DA87A6E1196, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x33D253FD995F1CE2` — Native ID `0x33D253FD995F1CE2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x33D253FD995F1CE2`
/// - C++ signature: `void _0x33D253FD995F1CE2(Hash p0, int p1)`
#[doc(alias = "_0x33D253FD995F1CE2")]
#[doc(alias = "N_0x33D253FD995F1CE2")]
#[inline]
pub fn _0x33d253fd995f1ce2(p0: Hash, p1: i32) {
    invoke(0x33D253FD995F1CE2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x33E6427C2AD626D6` — Native ID `0x33E6427C2AD626D6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x33E6427C2AD626D6`
/// - C++ signature: `void _0x33E6427C2AD626D6(int p0)`
#[doc(alias = "_0x33E6427C2AD626D6")]
#[doc(alias = "N_0x33E6427C2AD626D6")]
#[inline]
pub fn _0x33e6427c2ad626d6(p0: i32) {
    invoke(0x33E6427C2AD626D6, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x344BA8917949F47F` — Native ID `0x344BA8917949F47F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x344BA8917949F47F`
/// - C++ signature: `int _0x344BA8917949F47F(int p0)`
#[doc(alias = "_0x344BA8917949F47F")]
#[doc(alias = "N_0x344BA8917949F47F")]
#[inline]
pub fn _0x344ba8917949f47f(p0: i32) -> i32 {
    invoke(0x344BA8917949F47F, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x3485F4AEA9569DED` — Native ID `0x3485F4AEA9569DED` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3485F4AEA9569DED`
/// - C++ signature: `BOOL _0x3485F4AEA9569DED(int p0, int p1, Any p2)`
#[doc(alias = "_0x3485F4AEA9569DED")]
#[doc(alias = "N_0x3485F4AEA9569DED")]
#[inline]
pub fn _0x3485f4aea9569ded(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x3485F4AEA9569DED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x34F56E76DC3AA7C8` — Native ID `0x34F56E76DC3AA7C8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x34F56E76DC3AA7C8`
/// - C++ signature: `void _0x34F56E76DC3AA7C8(BOOL p0)`
#[doc(alias = "_0x34F56E76DC3AA7C8")]
#[doc(alias = "N_0x34F56E76DC3AA7C8")]
#[inline]
pub fn _0x34f56e76dc3aa7c8(p0: bool) {
    invoke(0x34F56E76DC3AA7C8, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x35C0E668B47569B5` — Native ID `0x35C0E668B47569B5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x35C0E668B47569B5`
/// - C++ signature: `void _0x35C0E668B47569B5(int p0)`
#[doc(alias = "_0x35C0E668B47569B5")]
#[doc(alias = "N_0x35C0E668B47569B5")]
#[inline]
pub fn _0x35c0e668b47569b5(p0: i32) {
    invoke(0x35C0E668B47569B5, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x35C71FAC24C9D519` — Native ID `0x35C71FAC24C9D519` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x35C71FAC24C9D519`
/// - C++ signature: `void _0x35C71FAC24C9D519(int p0, Vector3 p1)`
#[doc(alias = "_0x35C71FAC24C9D519")]
#[doc(alias = "N_0x35C71FAC24C9D519")]
#[inline]
pub fn _0x35c71fac24c9d519(p0: i32, p1: Vector3) {
    invoke(0x35C71FAC24C9D519, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x36281907A619C964` — Native ID `0x36281907A619C964` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x36281907A619C964`
/// - C++ signature: `BOOL _0x36281907A619C964(Entity p0, int p1)`
#[doc(alias = "_0x36281907A619C964")]
#[doc(alias = "N_0x36281907A619C964")]
#[inline]
pub fn _0x36281907a619c964(p0: Entity, p1: i32) -> bool {
    invoke(0x36281907A619C964, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3667B44F0B027E92` — Native ID `0x3667B44F0B027E92` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3667B44F0B027E92`
/// - C++ signature: `float _0x3667B44F0B027E92(Entity p0, int p1)`
#[doc(alias = "_0x3667B44F0B027E92")]
#[doc(alias = "N_0x3667B44F0B027E92")]
#[inline]
pub fn _0x3667b44f0b027e92(p0: Entity, p1: i32) -> f32 {
    invoke(0x3667B44F0B027E92, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x36689205015F57C6` — Native ID `0x36689205015F57C6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x36689205015F57C6`
/// - C++ signature: `void _0x36689205015F57C6(int p0, Vector3 p1)`
#[doc(alias = "_0x36689205015F57C6")]
#[doc(alias = "N_0x36689205015F57C6")]
#[inline]
pub fn _0x36689205015f57c6(p0: i32, p1: Vector3) {
    invoke(0x36689205015F57C6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x370CEFE995818886` — Native ID `0x370CEFE995818886` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x370CEFE995818886`
/// - C++ signature: `void _0x370CEFE995818886(float p0)`
#[doc(alias = "_0x370CEFE995818886")]
#[doc(alias = "N_0x370CEFE995818886")]
#[inline]
pub fn _0x370cefe995818886(p0: f32) {
    invoke(0x370CEFE995818886, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x37108DFD10146EFA` — Native ID `0x37108DFD10146EFA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x37108DFD10146EFA`
/// - C++ signature: `void _0x37108DFD10146EFA(BOOL p0)`
#[doc(alias = "_0x37108DFD10146EFA")]
#[doc(alias = "N_0x37108DFD10146EFA")]
#[inline]
pub fn _0x37108dfd10146efa(p0: bool) {
    invoke(0x37108DFD10146EFA, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x379D9C2ABBEBA368` — Native ID `0x379D9C2ABBEBA368` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x379D9C2ABBEBA368`
/// - C++ signature: `BOOL _0x379D9C2ABBEBA368()`
#[doc(alias = "_0x379D9C2ABBEBA368")]
#[doc(alias = "N_0x379D9C2ABBEBA368")]
#[inline]
pub fn _0x379d9c2abbeba368() -> bool {
    invoke(0x379D9C2ABBEBA368, |_| {})
}

/// `PLAYER::_0x382E44B1F99F91B5` — Native ID `0x382E44B1F99F91B5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x382E44B1F99F91B5`
/// - C++ signature: `BOOL _0x382E44B1F99F91B5(int p0, Any p1)`
#[doc(alias = "_0x382E44B1F99F91B5")]
#[doc(alias = "N_0x382E44B1F99F91B5")]
#[inline]
pub fn _0x382e44b1f99f91b5(p0: i32, p1: Any) -> bool {
    invoke(0x382E44B1F99F91B5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3917CCB414B4228D` — Native ID `0x3917CCB414B4228D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3917CCB414B4228D`
/// - C++ signature: `Any _0x3917CCB414B4228D(int p0, int p1, int p2, BOOL p3, Any p4, int p5)`
#[doc(alias = "_0x3917CCB414B4228D")]
#[doc(alias = "N_0x3917CCB414B4228D")]
#[inline]
pub fn _0x3917ccb414b4228d(p0: i32, p1: i32, p2: i32, p3: bool, p4: Any, p5: i32) -> Any {
    invoke(0x3917CCB414B4228D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PLAYER::_0x3960C73EA0A64600` — Native ID `0x3960C73EA0A64600` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3960C73EA0A64600`
/// - C++ signature: `BOOL _0x3960C73EA0A64600(int p0)`
#[doc(alias = "_0x3960C73EA0A64600")]
#[doc(alias = "N_0x3960C73EA0A64600")]
#[inline]
pub fn _0x3960c73ea0a64600(p0: i32) -> bool {
    invoke(0x3960C73EA0A64600, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x3A33291F0FB70F9A` — Native ID `0x3A33291F0FB70F9A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3A33291F0FB70F9A`
/// - C++ signature: `void _0x3A33291F0FB70F9A()`
#[doc(alias = "_0x3A33291F0FB70F9A")]
#[doc(alias = "N_0x3A33291F0FB70F9A")]
#[inline]
pub fn _0x3a33291f0fb70f9a() {
    invoke(0x3A33291F0FB70F9A, |_| {})
}

/// `PLAYER::_0x3AF152C8B50EC629` — Native ID `0x3AF152C8B50EC629` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3AF152C8B50EC629`
/// - C++ signature: `void _0x3AF152C8B50EC629(int p0, float p1)`
#[doc(alias = "_0x3AF152C8B50EC629")]
#[doc(alias = "N_0x3AF152C8B50EC629")]
#[inline]
pub fn _0x3af152c8b50ec629(p0: i32, p1: f32) {
    invoke(0x3AF152C8B50EC629, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3BD829C2732F126A` — Native ID `0x3BD829C2732F126A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3BD829C2732F126A`
/// - C++ signature: `int _0x3BD829C2732F126A(int p0)`
#[doc(alias = "_0x3BD829C2732F126A")]
#[doc(alias = "N_0x3BD829C2732F126A")]
#[inline]
pub fn _0x3bd829c2732f126a(p0: i32) -> i32 {
    invoke(0x3BD829C2732F126A, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x3CEB6BF68C309CC0` — Native ID `0x3CEB6BF68C309CC0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3CEB6BF68C309CC0`
/// - C++ signature: `void _0x3CEB6BF68C309CC0(int p0, int p1)`
#[doc(alias = "_0x3CEB6BF68C309CC0")]
#[doc(alias = "N_0x3CEB6BF68C309CC0")]
#[inline]
pub fn _0x3ceb6bf68c309cc0(p0: i32, p1: i32) {
    invoke(0x3CEB6BF68C309CC0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3D243633C505CAE3` — Native ID `0x3D243633C505CAE3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3D243633C505CAE3`
/// - C++ signature: `void _0x3D243633C505CAE3(int p0, float p1)`
#[doc(alias = "_0x3D243633C505CAE3")]
#[doc(alias = "N_0x3D243633C505CAE3")]
#[inline]
pub fn _0x3d243633c505cae3(p0: i32, p1: f32) {
    invoke(0x3D243633C505CAE3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3D2CC1941DB023F0` — Native ID `0x3D2CC1941DB023F0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3D2CC1941DB023F0`
/// - C++ signature: `float _0x3D2CC1941DB023F0(int p0)`
#[doc(alias = "_0x3D2CC1941DB023F0")]
#[doc(alias = "N_0x3D2CC1941DB023F0")]
#[inline]
pub fn _0x3d2cc1941db023f0(p0: i32) -> f32 {
    invoke(0x3D2CC1941DB023F0, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x3DF5AF260BEF017B` — Native ID `0x3DF5AF260BEF017B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3DF5AF260BEF017B`
/// - C++ signature: `void _0x3DF5AF260BEF017B(int p0, int p1)`
#[doc(alias = "_0x3DF5AF260BEF017B")]
#[doc(alias = "N_0x3DF5AF260BEF017B")]
#[inline]
pub fn _0x3df5af260bef017b(p0: i32, p1: i32) {
    invoke(0x3DF5AF260BEF017B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3E19E6E89A725429` — Native ID `0x3E19E6E89A725429` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3E19E6E89A725429`
/// - C++ signature: `void _0x3E19E6E89A725429(int p0, Any p1)`
#[doc(alias = "_0x3E19E6E89A725429")]
#[doc(alias = "N_0x3E19E6E89A725429")]
#[inline]
pub fn _0x3e19e6e89a725429(p0: i32, p1: Any) {
    invoke(0x3E19E6E89A725429, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3EE8264B24D69DA8` — Native ID `0x3EE8264B24D69DA8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3EE8264B24D69DA8`
/// - C++ signature: `void _0x3EE8264B24D69DA8(int p0, float p1)`
#[doc(alias = "_0x3EE8264B24D69DA8")]
#[doc(alias = "N_0x3EE8264B24D69DA8")]
#[inline]
pub fn _0x3ee8264b24d69da8(p0: i32, p1: f32) {
    invoke(0x3EE8264B24D69DA8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3F29BC097139E9E0` — Native ID `0x3F29BC097139E9E0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3F29BC097139E9E0`
/// - C++ signature: `void _0x3F29BC097139E9E0(int p0)`
#[doc(alias = "_0x3F29BC097139E9E0")]
#[doc(alias = "N_0x3F29BC097139E9E0")]
#[inline]
pub fn _0x3f29bc097139e9e0(p0: i32) {
    invoke(0x3F29BC097139E9E0, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x3F46B351D9994B21` — Native ID `0x3F46B351D9994B21` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3F46B351D9994B21`
/// - C++ signature: `void _0x3F46B351D9994B21(int p0, Hash p1)`
#[doc(alias = "_0x3F46B351D9994B21")]
#[doc(alias = "N_0x3F46B351D9994B21")]
#[inline]
pub fn _0x3f46b351d9994b21(p0: i32, p1: Hash) {
    invoke(0x3F46B351D9994B21, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x3F4D07D3293F5738` — Native ID `0x3F4D07D3293F5738` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3F4D07D3293F5738`
/// - C++ signature: `void _0x3F4D07D3293F5738(Entity p0, BOOL p1)`
#[doc(alias = "_0x3F4D07D3293F5738")]
#[doc(alias = "N_0x3F4D07D3293F5738")]
#[inline]
pub fn _0x3f4d07d3293f5738(p0: Entity, p1: bool) {
    invoke(0x3F4D07D3293F5738, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x40077D8A2516D4DC` — Native ID `0x40077D8A2516D4DC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x40077D8A2516D4DC`
/// - C++ signature: `BOOL _0x40077D8A2516D4DC()`
#[doc(alias = "_0x40077D8A2516D4DC")]
#[doc(alias = "N_0x40077D8A2516D4DC")]
#[inline]
pub fn _0x40077d8a2516d4dc() -> bool {
    invoke(0x40077D8A2516D4DC, |_| {})
}

/// `PLAYER::_0x4095C5D4D9C37B64` — Native ID `0x4095C5D4D9C37B64` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4095C5D4D9C37B64`
/// - C++ signature: `void _0x4095C5D4D9C37B64(int p0, float p1)`
#[doc(alias = "_0x4095C5D4D9C37B64")]
#[doc(alias = "N_0x4095C5D4D9C37B64")]
#[inline]
pub fn _0x4095c5d4d9c37b64(p0: i32, p1: f32) {
    invoke(0x4095C5D4D9C37B64, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x40BAB5B3BF4A5426` — Native ID `0x40BAB5B3BF4A5426` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x40BAB5B3BF4A5426`
/// - C++ signature: `void _0x40BAB5B3BF4A5426(Entity p0, BOOL p1, int p2, float p3, float p4)`
#[doc(alias = "_0x40BAB5B3BF4A5426")]
#[doc(alias = "N_0x40BAB5B3BF4A5426")]
#[inline]
pub fn _0x40bab5b3bf4a5426(p0: Entity, p1: bool, p2: i32, p3: f32, p4: f32) {
    invoke(0x40BAB5B3BF4A5426, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::_0x40CFD84F380A3AC0` — Native ID `0x40CFD84F380A3AC0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x40CFD84F380A3AC0`
/// - C++ signature: `void _0x40CFD84F380A3AC0(int p0, Any p1)`
#[doc(alias = "_0x40CFD84F380A3AC0")]
#[doc(alias = "N_0x40CFD84F380A3AC0")]
#[inline]
pub fn _0x40cfd84f380a3ac0(p0: i32, p1: Any) {
    invoke(0x40CFD84F380A3AC0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x40EE23F48CCDCC65` — Native ID `0x40EE23F48CCDCC65` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x40EE23F48CCDCC65`
/// - C++ signature: `BOOL _0x40EE23F48CCDCC65(Vector3 p0, Vector3 p1, int p2, Entity p3, int p4, BOOL p5)`
#[doc(alias = "_0x40EE23F48CCDCC65")]
#[doc(alias = "N_0x40EE23F48CCDCC65")]
#[inline]
pub fn _0x40ee23f48ccdcc65(p0: Vector3, p1: Vector3, p2: i32, p3: Entity, p4: i32, p5: bool) -> bool {
    invoke(0x40EE23F48CCDCC65, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PLAYER::_0x4120447EF3E09F9E` — Native ID `0x4120447EF3E09F9E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4120447EF3E09F9E`
/// - C++ signature: `BOOL _0x4120447EF3E09F9E(int p0, Any p1)`
#[doc(alias = "_0x4120447EF3E09F9E")]
#[doc(alias = "N_0x4120447EF3E09F9E")]
#[inline]
pub fn _0x4120447ef3e09f9e(p0: i32, p1: Any) -> bool {
    invoke(0x4120447EF3E09F9E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x43248C3614268FBD` — Native ID `0x43248C3614268FBD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x43248C3614268FBD`
/// - C++ signature: `int _0x43248C3614268FBD(Any p0, Any p1)`
#[doc(alias = "_0x43248C3614268FBD")]
#[doc(alias = "N_0x43248C3614268FBD")]
#[inline]
pub fn _0x43248c3614268fbd(p0: Any, p1: Any) -> i32 {
    invoke(0x43248C3614268FBD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x43DE909335093488` — Native ID `0x43DE909335093488` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x43DE909335093488`
/// - C++ signature: `void _0x43DE909335093488(int p0)`
#[doc(alias = "_0x43DE909335093488")]
#[doc(alias = "N_0x43DE909335093488")]
#[inline]
pub fn _0x43de909335093488(p0: i32) {
    invoke(0x43DE909335093488, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x4433B5071F5FDAB2` — Native ID `0x4433B5071F5FDAB2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4433B5071F5FDAB2`
/// - C++ signature: `BOOL _0x4433B5071F5FDAB2(int p0)`
#[doc(alias = "_0x4433B5071F5FDAB2")]
#[doc(alias = "N_0x4433B5071F5FDAB2")]
#[inline]
pub fn _0x4433b5071f5fdab2(p0: i32) -> bool {
    invoke(0x4433B5071F5FDAB2, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x452DF102B925F743` — Native ID `0x452DF102B925F743` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x452DF102B925F743`
/// - C++ signature: `BOOL _0x452DF102B925F743(int p0, int p1, Any p2)`
#[doc(alias = "_0x452DF102B925F743")]
#[doc(alias = "N_0x452DF102B925F743")]
#[inline]
pub fn _0x452df102b925f743(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x452DF102B925F743, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x4541F51EECC19AE1` — Native ID `0x4541F51EECC19AE1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4541F51EECC19AE1`
/// - C++ signature: `void _0x4541F51EECC19AE1(int p0)`
#[doc(alias = "_0x4541F51EECC19AE1")]
#[doc(alias = "N_0x4541F51EECC19AE1")]
#[inline]
pub fn _0x4541f51eecc19ae1(p0: i32) {
    invoke(0x4541F51EECC19AE1, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x45CF7A3B32D3D988` — Native ID `0x45CF7A3B32D3D988` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x45CF7A3B32D3D988`
/// - C++ signature: `BOOL _0x45CF7A3B32D3D988(int p0, Entity p1)`
#[doc(alias = "_0x45CF7A3B32D3D988")]
#[doc(alias = "N_0x45CF7A3B32D3D988")]
#[inline]
pub fn _0x45cf7a3b32d3d988(p0: i32, p1: Entity) -> bool {
    invoke(0x45CF7A3B32D3D988, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x45D685814FA02FEC` — Native ID `0x45D685814FA02FEC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x45D685814FA02FEC`
/// - C++ signature: `void _0x45D685814FA02FEC(int p0, float p1)`
#[doc(alias = "_0x45D685814FA02FEC")]
#[doc(alias = "N_0x45D685814FA02FEC")]
#[inline]
pub fn _0x45d685814fa02fec(p0: i32, p1: f32) {
    invoke(0x45D685814FA02FEC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x45E7400267E0181B` — Native ID `0x45E7400267E0181B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x45E7400267E0181B`
/// - C++ signature: `BOOL _0x45E7400267E0181B(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0x45E7400267E0181B")]
#[doc(alias = "N_0x45E7400267E0181B")]
#[inline]
pub fn _0x45e7400267e0181b(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0x45E7400267E0181B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x476D759F624BD885` — Native ID `0x476D759F624BD885` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x476D759F624BD885`
/// - C++ signature: `void _0x476D759F624BD885(int p0, Hash p1)`
#[doc(alias = "_0x476D759F624BD885")]
#[doc(alias = "N_0x476D759F624BD885")]
#[inline]
pub fn _0x476d759f624bd885(p0: i32, p1: Hash) {
    invoke(0x476D759F624BD885, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x481800777FFB3580` — Native ID `0x481800777FFB3580` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x481800777FFB3580`
/// - C++ signature: `BOOL _0x481800777FFB3580(Entity p0)`
#[doc(alias = "_0x481800777FFB3580")]
#[doc(alias = "N_0x481800777FFB3580")]
#[inline]
pub fn _0x481800777ffb3580(p0: Entity) -> bool {
    invoke(0x481800777FFB3580, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x484BDE13288DF543` — Native ID `0x484BDE13288DF543` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x484BDE13288DF543`
/// - C++ signature: `BOOL _0x484BDE13288DF543(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0x484BDE13288DF543")]
#[doc(alias = "N_0x484BDE13288DF543")]
#[inline]
pub fn _0x484bde13288df543(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0x484BDE13288DF543, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x48C6960883FA7617` — Native ID `0x48C6960883FA7617` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48C6960883FA7617`
/// - C++ signature: `BOOL _0x48C6960883FA7617(int p0, int p1, Any p2)`
#[doc(alias = "_0x48C6960883FA7617")]
#[doc(alias = "N_0x48C6960883FA7617")]
#[inline]
pub fn _0x48c6960883fa7617(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x48C6960883FA7617, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x4940038CC22DA48C` — Native ID `0x4940038CC22DA48C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4940038CC22DA48C`
/// - C++ signature: `BOOL _0x4940038CC22DA48C(Entity p0)`
#[doc(alias = "_0x4940038CC22DA48C")]
#[doc(alias = "N_0x4940038CC22DA48C")]
#[inline]
pub fn _0x4940038cc22da48c(p0: Entity) -> bool {
    invoke(0x4940038CC22DA48C, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x49C4F0018C4927CC` — Native ID `0x49C4F0018C4927CC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x49C4F0018C4927CC`
/// - C++ signature: `void _0x49C4F0018C4927CC(int p0, Any p1)`
#[doc(alias = "_0x49C4F0018C4927CC")]
#[doc(alias = "N_0x49C4F0018C4927CC")]
#[inline]
pub fn _0x49c4f0018c4927cc(p0: i32, p1: Any) {
    invoke(0x49C4F0018C4927CC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x49FA947272EDF6CF` — Native ID `0x49FA947272EDF6CF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x49FA947272EDF6CF`
/// - C++ signature: `void _0x49FA947272EDF6CF(Any p0)`
#[doc(alias = "_0x49FA947272EDF6CF")]
#[doc(alias = "N_0x49FA947272EDF6CF")]
#[inline]
pub fn _0x49fa947272edf6cf(p0: Any) {
    invoke(0x49FA947272EDF6CF, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x4A36708A59FA5270` — Native ID `0x4A36708A59FA5270` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4A36708A59FA5270`
/// - C++ signature: `void _0x4A36708A59FA5270(int p0, Any p1)`
#[doc(alias = "_0x4A36708A59FA5270")]
#[doc(alias = "N_0x4A36708A59FA5270")]
#[inline]
pub fn _0x4a36708a59fa5270(p0: i32, p1: Any) {
    invoke(0x4A36708A59FA5270, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x4A845CCF34305926` — Native ID `0x4A845CCF34305926` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4A845CCF34305926`
/// - C++ signature: `float _0x4A845CCF34305926(int p0)`
#[doc(alias = "_0x4A845CCF34305926")]
#[doc(alias = "N_0x4A845CCF34305926")]
#[inline]
pub fn _0x4a845ccf34305926(p0: i32) -> f32 {
    invoke(0x4A845CCF34305926, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x4A921D6297615511` — Native ID `0x4A921D6297615511` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4A921D6297615511`
/// - C++ signature: `void _0x4A921D6297615511(int p0)`
#[doc(alias = "_0x4A921D6297615511")]
#[doc(alias = "N_0x4A921D6297615511")]
#[inline]
pub fn _0x4a921d6297615511(p0: i32) {
    invoke(0x4A921D6297615511, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x4C2A12F35187DD87` — Native ID `0x4C2A12F35187DD87` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4C2A12F35187DD87`
/// - C++ signature: `BOOL _0x4C2A12F35187DD87(Entity p0)`
#[doc(alias = "_0x4C2A12F35187DD87")]
#[doc(alias = "N_0x4C2A12F35187DD87")]
#[inline]
pub fn _0x4c2a12f35187dd87(p0: Entity) -> bool {
    invoke(0x4C2A12F35187DD87, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x4C941FA2C85614FE` — Native ID `0x4C941FA2C85614FE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4C941FA2C85614FE`
/// - C++ signature: `int _0x4C941FA2C85614FE(Hash p0, Vector3 p1, Entity p2, Vector3 p3, BOOL p4, BOOL p5, int p6, BOOL p7, BOOL p8)`
#[doc(alias = "_0x4C941FA2C85614FE")]
#[doc(alias = "N_0x4C941FA2C85614FE")]
#[inline]
pub fn _0x4c941fa2c85614fe(p0: Hash, p1: Vector3, p2: Entity, p3: Vector3, p4: bool, p5: bool, p6: i32, p7: bool, p8: bool) -> i32 {
    invoke(0x4C941FA2C85614FE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
        push_arg(args, &p7);
        push_arg(args, &p8);
    })
}

/// `PLAYER::_0x4C95611645602345` — Native ID `0x4C95611645602345` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4C95611645602345`
/// - C++ signature: `BOOL _0x4C95611645602345(Hash p0)`
#[doc(alias = "_0x4C95611645602345")]
#[doc(alias = "N_0x4C95611645602345")]
#[inline]
pub fn _0x4c95611645602345(p0: Hash) -> bool {
    invoke(0x4C95611645602345, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x4D5F7DEC800379F1` — Native ID `0x4D5F7DEC800379F1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4D5F7DEC800379F1`
/// - C++ signature: `void _0x4D5F7DEC800379F1(int p0, Entity p1)`
#[doc(alias = "_0x4D5F7DEC800379F1")]
#[doc(alias = "N_0x4D5F7DEC800379F1")]
#[inline]
pub fn _0x4d5f7dec800379f1(p0: i32, p1: Entity) {
    invoke(0x4D5F7DEC800379F1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x4DE9EE52F9F0508C` — Native ID `0x4DE9EE52F9F0508C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4DE9EE52F9F0508C`
/// - C++ signature: `BOOL _0x4DE9EE52F9F0508C(int p0, Any p1)`
#[doc(alias = "_0x4DE9EE52F9F0508C")]
#[doc(alias = "N_0x4DE9EE52F9F0508C")]
#[inline]
pub fn _0x4de9ee52f9f0508c(p0: i32, p1: Any) -> bool {
    invoke(0x4DE9EE52F9F0508C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x4E2819059500D803` — Native ID `0x4E2819059500D803` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4E2819059500D803`
/// - C++ signature: `BOOL _0x4E2819059500D803(int p0, int p1, Any p2)`
#[doc(alias = "_0x4E2819059500D803")]
#[doc(alias = "N_0x4E2819059500D803")]
#[inline]
pub fn _0x4e2819059500d803(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x4E2819059500D803, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x4EC4A0C4EDAF53C4` — Native ID `0x4EC4A0C4EDAF53C4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4EC4A0C4EDAF53C4`
/// - C++ signature: `void _0x4EC4A0C4EDAF53C4(Entity p0, int p1, float p2)`
#[doc(alias = "_0x4EC4A0C4EDAF53C4")]
#[doc(alias = "N_0x4EC4A0C4EDAF53C4")]
#[inline]
pub fn _0x4ec4a0c4edaf53c4(p0: Entity, p1: i32, p2: f32) {
    invoke(0x4EC4A0C4EDAF53C4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x4EF83194F9141FBD` — Native ID `0x4EF83194F9141FBD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4EF83194F9141FBD`
/// - C++ signature: `void _0x4EF83194F9141FBD(Any p0, int p1, BOOL p2, int p3)`
#[doc(alias = "_0x4EF83194F9141FBD")]
#[doc(alias = "N_0x4EF83194F9141FBD")]
#[inline]
pub fn _0x4ef83194f9141fbd(p0: Any, p1: i32, p2: bool, p3: i32) {
    invoke(0x4EF83194F9141FBD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x4F82B1292711B1BA` — Native ID `0x4F82B1292711B1BA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4F82B1292711B1BA`
/// - C++ signature: `Entity _0x4F82B1292711B1BA(int p0, int p1)`
#[doc(alias = "_0x4F82B1292711B1BA")]
#[doc(alias = "N_0x4F82B1292711B1BA")]
#[inline]
pub fn _0x4f82b1292711b1ba(p0: i32, p1: i32) -> Entity {
    invoke(0x4F82B1292711B1BA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x4FA3A918D3A62600` — Native ID `0x4FA3A918D3A62600` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4FA3A918D3A62600`
/// - C++ signature: `void _0x4FA3A918D3A62600(Hash p0, float p1)`
#[doc(alias = "_0x4FA3A918D3A62600")]
#[doc(alias = "N_0x4FA3A918D3A62600")]
#[inline]
pub fn _0x4fa3a918d3a62600(p0: Hash, p1: f32) {
    invoke(0x4FA3A918D3A62600, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x4FBF328F0E1881D9` — Native ID `0x4FBF328F0E1881D9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4FBF328F0E1881D9`
/// - C++ signature: `void _0x4FBF328F0E1881D9(int p0, Entity p1, BOOL p2)`
#[doc(alias = "_0x4FBF328F0E1881D9")]
#[doc(alias = "N_0x4FBF328F0E1881D9")]
#[inline]
pub fn _0x4fbf328f0e1881d9(p0: i32, p1: Entity, p2: bool) {
    invoke(0x4FBF328F0E1881D9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x500B1E24F3ADC6D1` — Native ID `0x500B1E24F3ADC6D1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x500B1E24F3ADC6D1`
/// - C++ signature: `void _0x500B1E24F3ADC6D1(int p0, int p1, int p2)`
#[doc(alias = "_0x500B1E24F3ADC6D1")]
#[doc(alias = "N_0x500B1E24F3ADC6D1")]
#[inline]
pub fn _0x500b1e24f3adc6d1(p0: i32, p1: i32, p2: i32) {
    invoke(0x500B1E24F3ADC6D1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x5200D00C0C67AB21` — Native ID `0x5200D00C0C67AB21` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5200D00C0C67AB21`
/// - C++ signature: `int _0x5200D00C0C67AB21(int p0)`
#[doc(alias = "_0x5200D00C0C67AB21")]
#[doc(alias = "N_0x5200D00C0C67AB21")]
#[inline]
pub fn _0x5200d00c0c67ab21(p0: i32) -> i32 {
    invoke(0x5200D00C0C67AB21, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x5223E33416987939` — Native ID `0x5223E33416987939` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5223E33416987939`
/// - C++ signature: `void _0x5223E33416987939(int p0, Any p1)`
#[doc(alias = "_0x5223E33416987939")]
#[doc(alias = "N_0x5223E33416987939")]
#[inline]
pub fn _0x5223e33416987939(p0: i32, p1: Any) {
    invoke(0x5223E33416987939, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x52BAA7CC38F38D5B` — Native ID `0x52BAA7CC38F38D5B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x52BAA7CC38F38D5B`
/// - C++ signature: `void _0x52BAA7CC38F38D5B(Any p0)`
#[doc(alias = "_0x52BAA7CC38F38D5B")]
#[doc(alias = "N_0x52BAA7CC38F38D5B")]
#[inline]
pub fn _0x52baa7cc38f38d5b(p0: Any) {
    invoke(0x52BAA7CC38F38D5B, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x52D6F505B13A14A4` — Native ID `0x52D6F505B13A14A4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x52D6F505B13A14A4`
/// - C++ signature: `void _0x52D6F505B13A14A4(int p0)`
#[doc(alias = "_0x52D6F505B13A14A4")]
#[doc(alias = "N_0x52D6F505B13A14A4")]
#[inline]
pub fn _0x52d6f505b13a14a4(p0: i32) {
    invoke(0x52D6F505B13A14A4, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x54A7A9BEF9C3D1B2` — Native ID `0x54A7A9BEF9C3D1B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x54A7A9BEF9C3D1B2`
/// - C++ signature: `void _0x54A7A9BEF9C3D1B2(int p0, BOOL p1)`
#[doc(alias = "_0x54A7A9BEF9C3D1B2")]
#[doc(alias = "N_0x54A7A9BEF9C3D1B2")]
#[inline]
pub fn _0x54a7a9bef9c3d1b2(p0: i32, p1: bool) {
    invoke(0x54A7A9BEF9C3D1B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x54EB353FB695866D` — Native ID `0x54EB353FB695866D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x54EB353FB695866D`
/// - C++ signature: `float _0x54EB353FB695866D(Entity p0)`
#[doc(alias = "_0x54EB353FB695866D")]
#[doc(alias = "N_0x54EB353FB695866D")]
#[inline]
pub fn _0x54eb353fb695866d(p0: Entity) -> f32 {
    invoke(0x54EB353FB695866D, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x57B35A271FB52BD2` — Native ID `0x57B35A271FB52BD2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x57B35A271FB52BD2`
/// - C++ signature: `void _0x57B35A271FB52BD2(Entity p0, float p1, BOOL p2)`
#[doc(alias = "_0x57B35A271FB52BD2")]
#[doc(alias = "N_0x57B35A271FB52BD2")]
#[inline]
pub fn _0x57b35a271fb52bd2(p0: Entity, p1: f32, p2: bool) {
    invoke(0x57B35A271FB52BD2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x57CE93EFA49B9295` — Native ID `0x57CE93EFA49B9295` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x57CE93EFA49B9295`
/// - C++ signature: `int _0x57CE93EFA49B9295(Hash p0, int p1)`
#[doc(alias = "_0x57CE93EFA49B9295")]
#[doc(alias = "N_0x57CE93EFA49B9295")]
#[inline]
pub fn _0x57ce93efa49b9295(p0: Hash, p1: i32) -> i32 {
    invoke(0x57CE93EFA49B9295, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x58ECF63BF0556EC8` — Native ID `0x58ECF63BF0556EC8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x58ECF63BF0556EC8`
/// - C++ signature: `void _0x58ECF63BF0556EC8(int p0, Vector3 p1, float p2)`
#[doc(alias = "_0x58ECF63BF0556EC8")]
#[doc(alias = "N_0x58ECF63BF0556EC8")]
#[inline]
pub fn _0x58ecf63bf0556ec8(p0: i32, p1: Vector3, p2: f32) {
    invoke(0x58ECF63BF0556EC8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x58ED5B3D7759DB80` — Native ID `0x58ED5B3D7759DB80` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x58ED5B3D7759DB80`
/// - C++ signature: `void _0x58ED5B3D7759DB80(int p0, float p1)`
#[doc(alias = "_0x58ED5B3D7759DB80")]
#[doc(alias = "N_0x58ED5B3D7759DB80")]
#[inline]
pub fn _0x58ed5b3d7759db80(p0: i32, p1: f32) {
    invoke(0x58ED5B3D7759DB80, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x5960D85E51D7D4E1` — Native ID `0x5960D85E51D7D4E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5960D85E51D7D4E1`
/// - C++ signature: `void _0x5960D85E51D7D4E1(int p0)`
#[doc(alias = "_0x5960D85E51D7D4E1")]
#[doc(alias = "N_0x5960D85E51D7D4E1")]
#[inline]
pub fn _0x5960d85e51d7d4e1(p0: i32) {
    invoke(0x5960D85E51D7D4E1, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x5A42A88C8E7AD8BB` — Native ID `0x5A42A88C8E7AD8BB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5A42A88C8E7AD8BB`
/// - C++ signature: `void _0x5A42A88C8E7AD8BB(int p0, int p1, int p2)`
#[doc(alias = "_0x5A42A88C8E7AD8BB")]
#[doc(alias = "N_0x5A42A88C8E7AD8BB")]
#[inline]
pub fn _0x5a42a88c8e7ad8bb(p0: i32, p1: i32, p2: i32) {
    invoke(0x5A42A88C8E7AD8BB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x5A8ADE4B0F7A70F5` — Native ID `0x5A8ADE4B0F7A70F5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5A8ADE4B0F7A70F5`
/// - C++ signature: `void _0x5A8ADE4B0F7A70F5(int p0, int p1)`
#[doc(alias = "_0x5A8ADE4B0F7A70F5")]
#[doc(alias = "N_0x5A8ADE4B0F7A70F5")]
#[inline]
pub fn _0x5a8ade4b0f7a70f5(p0: i32, p1: i32) {
    invoke(0x5A8ADE4B0F7A70F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x5B05B42C8B16249B` — Native ID `0x5B05B42C8B16249B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5B05B42C8B16249B`
/// - C++ signature: `void _0x5B05B42C8B16249B(BOOL p0)`
#[doc(alias = "_0x5B05B42C8B16249B")]
#[doc(alias = "N_0x5B05B42C8B16249B")]
#[inline]
pub fn _0x5b05b42c8b16249b(p0: bool) {
    invoke(0x5B05B42C8B16249B, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x5BAF165C48306867` — Native ID `0x5BAF165C48306867` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5BAF165C48306867`
/// - C++ signature: `void _0x5BAF165C48306867()`
#[doc(alias = "_0x5BAF165C48306867")]
#[doc(alias = "N_0x5BAF165C48306867")]
#[inline]
pub fn _0x5baf165c48306867() {
    invoke(0x5BAF165C48306867, |_| {})
}

/// `PLAYER::_0x5C14911DCD0BCDF9` — Native ID `0x5C14911DCD0BCDF9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5C14911DCD0BCDF9`
/// - C++ signature: `void _0x5C14911DCD0BCDF9(Entity p0, float p1)`
#[doc(alias = "_0x5C14911DCD0BCDF9")]
#[doc(alias = "N_0x5C14911DCD0BCDF9")]
#[inline]
pub fn _0x5c14911dcd0bcdf9(p0: Entity, p1: f32) {
    invoke(0x5C14911DCD0BCDF9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x5C2CB31B3FF34ADB` — Native ID `0x5C2CB31B3FF34ADB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5C2CB31B3FF34ADB`
/// - C++ signature: `Entity _0x5C2CB31B3FF34ADB()`
#[doc(alias = "_0x5C2CB31B3FF34ADB")]
#[doc(alias = "N_0x5C2CB31B3FF34ADB")]
#[inline]
pub fn _0x5c2cb31b3ff34adb() -> Entity {
    invoke(0x5C2CB31B3FF34ADB, |_| {})
}

/// `PLAYER::_0x5C7300FDB87C96D6` — Native ID `0x5C7300FDB87C96D6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5C7300FDB87C96D6`
/// - C++ signature: `void _0x5C7300FDB87C96D6(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x5C7300FDB87C96D6")]
#[doc(alias = "N_0x5C7300FDB87C96D6")]
#[inline]
pub fn _0x5c7300fdb87c96d6(p0: Entity, p1: bool, p2: bool) {
    invoke(0x5C7300FDB87C96D6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x5C99C16D0BAD88EF` — Native ID `0x5C99C16D0BAD88EF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5C99C16D0BAD88EF`
/// - C++ signature: `void _0x5C99C16D0BAD88EF(Entity p0, int p1)`
#[doc(alias = "_0x5C99C16D0BAD88EF")]
#[doc(alias = "N_0x5C99C16D0BAD88EF")]
#[inline]
pub fn _0x5c99c16d0bad88ef(p0: Entity, p1: i32) {
    invoke(0x5C99C16D0BAD88EF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x5CFF2D77BF7C43F5` — Native ID `0x5CFF2D77BF7C43F5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5CFF2D77BF7C43F5`
/// - C++ signature: `void _0x5CFF2D77BF7C43F5(int p0)`
#[doc(alias = "_0x5CFF2D77BF7C43F5")]
#[doc(alias = "N_0x5CFF2D77BF7C43F5")]
#[inline]
pub fn _0x5cff2d77bf7c43f5(p0: i32) {
    invoke(0x5CFF2D77BF7C43F5, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x5D4685E6C5EFEE4F` — Native ID `0x5D4685E6C5EFEE4F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5D4685E6C5EFEE4F`
/// - C++ signature: `void _0x5D4685E6C5EFEE4F()`
#[doc(alias = "_0x5D4685E6C5EFEE4F")]
#[doc(alias = "N_0x5D4685E6C5EFEE4F")]
#[inline]
pub fn _0x5d4685e6c5efee4f() {
    invoke(0x5D4685E6C5EFEE4F, |_| {})
}

/// `PLAYER::_0x5E217FC139B197E3` — Native ID `0x5E217FC139B197E3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5E217FC139B197E3`
/// - C++ signature: `void _0x5E217FC139B197E3(int p0, Any p1)`
#[doc(alias = "_0x5E217FC139B197E3")]
#[doc(alias = "N_0x5E217FC139B197E3")]
#[inline]
pub fn _0x5e217fc139b197e3(p0: i32, p1: Any) {
    invoke(0x5E217FC139B197E3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x5F097CD78E049BE2` — Native ID `0x5F097CD78E049BE2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5F097CD78E049BE2`
/// - C++ signature: `void _0x5F097CD78E049BE2()`
#[doc(alias = "_0x5F097CD78E049BE2")]
#[doc(alias = "N_0x5F097CD78E049BE2")]
#[inline]
pub fn _0x5f097cd78e049be2() {
    invoke(0x5F097CD78E049BE2, |_| {})
}

/// `PLAYER::_0x5F1FCCF0AE7A57DB` — Native ID `0x5F1FCCF0AE7A57DB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5F1FCCF0AE7A57DB`
/// - C++ signature: `BOOL _0x5F1FCCF0AE7A57DB(int p0)`
#[doc(alias = "_0x5F1FCCF0AE7A57DB")]
#[doc(alias = "N_0x5F1FCCF0AE7A57DB")]
#[inline]
pub fn _0x5f1fccf0ae7a57db(p0: i32) -> bool {
    invoke(0x5F1FCCF0AE7A57DB, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x5FA7F3EA1E9AB816` — Native ID `0x5FA7F3EA1E9AB816` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5FA7F3EA1E9AB816`
/// - C++ signature: `void _0x5FA7F3EA1E9AB816(Any p0)`
#[doc(alias = "_0x5FA7F3EA1E9AB816")]
#[doc(alias = "N_0x5FA7F3EA1E9AB816")]
#[inline]
pub fn _0x5fa7f3ea1e9ab816(p0: Any) {
    invoke(0x5FA7F3EA1E9AB816, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x6123E19EF13A5583` — Native ID `0x6123E19EF13A5583` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6123E19EF13A5583`
/// - C++ signature: `BOOL _0x6123E19EF13A5583(int p0)`
#[doc(alias = "_0x6123E19EF13A5583")]
#[doc(alias = "N_0x6123E19EF13A5583")]
#[inline]
pub fn _0x6123e19ef13a5583(p0: i32) -> bool {
    invoke(0x6123E19EF13A5583, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x6176263D9ADFEB38` — Native ID `0x6176263D9ADFEB38` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6176263D9ADFEB38`
/// - C++ signature: `void _0x6176263D9ADFEB38(Hash p0, Entity p1, Any p2)`
#[doc(alias = "_0x6176263D9ADFEB38")]
#[doc(alias = "N_0x6176263D9ADFEB38")]
#[inline]
pub fn _0x6176263d9adfeb38(p0: Hash, p1: Entity, p2: Any) {
    invoke(0x6176263D9ADFEB38, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x618C23260BB535A9` — Native ID `0x618C23260BB535A9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x618C23260BB535A9`
/// - C++ signature: `BOOL _0x618C23260BB535A9()`
#[doc(alias = "_0x618C23260BB535A9")]
#[doc(alias = "N_0x618C23260BB535A9")]
#[inline]
pub fn _0x618c23260bb535a9() -> bool {
    invoke(0x618C23260BB535A9, |_| {})
}

/// `PLAYER::_0x61A08CBC8E835091` — Native ID `0x61A08CBC8E835091` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x61A08CBC8E835091`
/// - C++ signature: `BOOL _0x61A08CBC8E835091(int p0, int p1)`
#[doc(alias = "_0x61A08CBC8E835091")]
#[doc(alias = "N_0x61A08CBC8E835091")]
#[inline]
pub fn _0x61a08cbc8e835091(p0: i32, p1: i32) -> bool {
    invoke(0x61A08CBC8E835091, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x6289CDECA0F87635` — Native ID `0x6289CDECA0F87635` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6289CDECA0F87635`
/// - C++ signature: `BOOL _0x6289CDECA0F87635(Entity p0, int p1)`
#[doc(alias = "_0x6289CDECA0F87635")]
#[doc(alias = "N_0x6289CDECA0F87635")]
#[inline]
pub fn _0x6289cdeca0f87635(p0: Entity, p1: i32) -> bool {
    invoke(0x6289CDECA0F87635, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x62D6FDFEA82F839E` — Native ID `0x62D6FDFEA82F839E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x62D6FDFEA82F839E`
/// - C++ signature: `void _0x62D6FDFEA82F839E(int p0)`
#[doc(alias = "_0x62D6FDFEA82F839E")]
#[doc(alias = "N_0x62D6FDFEA82F839E")]
#[inline]
pub fn _0x62d6fdfea82f839e(p0: i32) {
    invoke(0x62D6FDFEA82F839E, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x6377BDA09140EF83` — Native ID `0x6377BDA09140EF83` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6377BDA09140EF83`
/// - C++ signature: `void _0x6377BDA09140EF83(int p0, int p1)`
#[doc(alias = "_0x6377BDA09140EF83")]
#[doc(alias = "N_0x6377BDA09140EF83")]
#[inline]
pub fn _0x6377bda09140ef83(p0: i32, p1: i32) {
    invoke(0x6377BDA09140EF83, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x644F42ECD6C19481` — Native ID `0x644F42ECD6C19481` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x644F42ECD6C19481`
/// - C++ signature: `void _0x644F42ECD6C19481(BOOL p0)`
#[doc(alias = "_0x644F42ECD6C19481")]
#[doc(alias = "N_0x644F42ECD6C19481")]
#[inline]
pub fn _0x644f42ecd6c19481(p0: bool) {
    invoke(0x644F42ECD6C19481, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x6462C1BE6BD5B700` — Native ID `0x6462C1BE6BD5B700` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6462C1BE6BD5B700`
/// - C++ signature: `void _0x6462C1BE6BD5B700(Hash p0, Entity p1, Any p2)`
#[doc(alias = "_0x6462C1BE6BD5B700")]
#[doc(alias = "N_0x6462C1BE6BD5B700")]
#[inline]
pub fn _0x6462c1be6bd5b700(p0: Hash, p1: Entity, p2: Any) {
    invoke(0x6462C1BE6BD5B700, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x6537F43C1BA186C5` — Native ID `0x6537F43C1BA186C5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6537F43C1BA186C5`
/// - C++ signature: `BOOL _0x6537F43C1BA186C5(int p0, int p1, Any p2)`
#[doc(alias = "_0x6537F43C1BA186C5")]
#[doc(alias = "N_0x6537F43C1BA186C5")]
#[inline]
pub fn _0x6537f43c1ba186c5(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x6537F43C1BA186C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x653DF80E741CFB2E` — Native ID `0x653DF80E741CFB2E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x653DF80E741CFB2E`
/// - C++ signature: `BOOL _0x653DF80E741CFB2E(int p0, Entity p1, Vector3 p2, float p3, float p4)`
#[doc(alias = "_0x653DF80E741CFB2E")]
#[doc(alias = "N_0x653DF80E741CFB2E")]
#[inline]
pub fn _0x653df80e741cfb2e(p0: i32, p1: Entity, p2: Vector3, p3: f32, p4: f32) -> bool {
    invoke(0x653DF80E741CFB2E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::_0x65C66DBA6C3C6A4B` — Native ID `0x65C66DBA6C3C6A4B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x65C66DBA6C3C6A4B`
/// - C++ signature: `BOOL _0x65C66DBA6C3C6A4B(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0x65C66DBA6C3C6A4B")]
#[doc(alias = "N_0x65C66DBA6C3C6A4B")]
#[inline]
pub fn _0x65c66dba6c3c6a4b(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0x65C66DBA6C3C6A4B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x66290311F0CBB909` — Native ID `0x66290311F0CBB909` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x66290311F0CBB909`
/// - C++ signature: `BOOL _0x66290311F0CBB909()`
#[doc(alias = "_0x66290311F0CBB909")]
#[doc(alias = "N_0x66290311F0CBB909")]
#[inline]
pub fn _0x66290311f0cbb909() -> bool {
    invoke(0x66290311F0CBB909, |_| {})
}

/// `PLAYER::_0x67EA04702D722FD5` — Native ID `0x67EA04702D722FD5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67EA04702D722FD5`
/// - C++ signature: `BOOL _0x67EA04702D722FD5(int p0, int p1, Any p2)`
#[doc(alias = "_0x67EA04702D722FD5")]
#[doc(alias = "N_0x67EA04702D722FD5")]
#[inline]
pub fn _0x67ea04702d722fd5(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x67EA04702D722FD5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x67F00F0822E9711A` — Native ID `0x67F00F0822E9711A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67F00F0822E9711A`
/// - C++ signature: `int _0x67F00F0822E9711A(int p0)`
#[doc(alias = "_0x67F00F0822E9711A")]
#[doc(alias = "N_0x67F00F0822E9711A")]
#[inline]
pub fn _0x67f00f0822e9711a(p0: i32) -> i32 {
    invoke(0x67F00F0822E9711A, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x6835F9ADE2D4DF71` — Native ID `0x6835F9ADE2D4DF71` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6835F9ADE2D4DF71`
/// - C++ signature: `void _0x6835F9ADE2D4DF71(int p0, BOOL p1, float p2, BOOL p3, float p4)`
#[doc(alias = "_0x6835F9ADE2D4DF71")]
#[doc(alias = "N_0x6835F9ADE2D4DF71")]
#[inline]
pub fn _0x6835f9ade2d4df71(p0: i32, p1: bool, p2: f32, p3: bool, p4: f32) {
    invoke(0x6835F9ADE2D4DF71, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::_0x6880512C68E877A4` — Native ID `0x6880512C68E877A4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6880512C68E877A4`
/// - C++ signature: `void _0x6880512C68E877A4(int p0, Hash p1, int p2)`
#[doc(alias = "_0x6880512C68E877A4")]
#[doc(alias = "N_0x6880512C68E877A4")]
#[inline]
pub fn _0x6880512c68e877a4(p0: i32, p1: Hash, p2: i32) {
    invoke(0x6880512C68E877A4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x68AB1A770D784686` — Native ID `0x68AB1A770D784686` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x68AB1A770D784686`
/// - C++ signature: `void _0x68AB1A770D784686(int p0, float p1)`
#[doc(alias = "_0x68AB1A770D784686")]
#[doc(alias = "N_0x68AB1A770D784686")]
#[inline]
pub fn _0x68ab1a770d784686(p0: i32, p1: f32) {
    invoke(0x68AB1A770D784686, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x68BFF247DAC48441` — Native ID `0x68BFF247DAC48441` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x68BFF247DAC48441`
/// - C++ signature: `BOOL _0x68BFF247DAC48441(int p0, Entity p1)`
#[doc(alias = "_0x68BFF247DAC48441")]
#[doc(alias = "N_0x68BFF247DAC48441")]
#[inline]
pub fn _0x68bff247dac48441(p0: i32, p1: Entity) -> bool {
    invoke(0x68BFF247DAC48441, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x6A6B0A7AC35D2D29` — Native ID `0x6A6B0A7AC35D2D29` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A6B0A7AC35D2D29`
/// - C++ signature: `BOOL _0x6A6B0A7AC35D2D29(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0x6A6B0A7AC35D2D29")]
#[doc(alias = "N_0x6A6B0A7AC35D2D29")]
#[inline]
pub fn _0x6a6b0a7ac35d2d29(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0x6A6B0A7AC35D2D29, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x6A9862855B3B2CB4` — Native ID `0x6A9862855B3B2CB4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A9862855B3B2CB4`
/// - C++ signature: `void _0x6A9862855B3B2CB4(Any p0)`
#[doc(alias = "_0x6A9862855B3B2CB4")]
#[doc(alias = "N_0x6A9862855B3B2CB4")]
#[inline]
pub fn _0x6a9862855b3b2cb4(p0: Any) {
    invoke(0x6A9862855B3B2CB4, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x6AB115D955C103DB` — Native ID `0x6AB115D955C103DB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6AB115D955C103DB`
/// - C++ signature: `BOOL _0x6AB115D955C103DB(int p0, Any p1)`
#[doc(alias = "_0x6AB115D955C103DB")]
#[doc(alias = "N_0x6AB115D955C103DB")]
#[inline]
pub fn _0x6ab115d955c103db(p0: i32, p1: Any) -> bool {
    invoke(0x6AB115D955C103DB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x6BE770A989A03770` — Native ID `0x6BE770A989A03770` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6BE770A989A03770`
/// - C++ signature: `void _0x6BE770A989A03770()`
#[doc(alias = "_0x6BE770A989A03770")]
#[doc(alias = "N_0x6BE770A989A03770")]
#[inline]
pub fn _0x6be770a989a03770() {
    invoke(0x6BE770A989A03770, |_| {})
}

/// `PLAYER::_0x6C86541175C8A400` — Native ID `0x6C86541175C8A400` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6C86541175C8A400`
/// - C++ signature: `BOOL _0x6C86541175C8A400(int p0, int p1, Any p2)`
#[doc(alias = "_0x6C86541175C8A400")]
#[doc(alias = "N_0x6C86541175C8A400")]
#[inline]
pub fn _0x6c86541175c8a400(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x6C86541175C8A400, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x6CCA5195C8F61FA8` — Native ID `0x6CCA5195C8F61FA8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6CCA5195C8F61FA8`
/// - C++ signature: `BOOL _0x6CCA5195C8F61FA8(Hash p0)`
#[doc(alias = "_0x6CCA5195C8F61FA8")]
#[doc(alias = "N_0x6CCA5195C8F61FA8")]
#[inline]
pub fn _0x6cca5195c8f61fa8(p0: Hash) -> bool {
    invoke(0x6CCA5195C8F61FA8, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x6D028598F91FEBEC` — Native ID `0x6D028598F91FEBEC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6D028598F91FEBEC`
/// - C++ signature: `void _0x6D028598F91FEBEC(int p0, Vector3 p1)`
#[doc(alias = "_0x6D028598F91FEBEC")]
#[doc(alias = "N_0x6D028598F91FEBEC")]
#[inline]
pub fn _0x6d028598f91febec(p0: i32, p1: Vector3) {
    invoke(0x6D028598F91FEBEC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x6DE1B7DFF88BCCBE` — Native ID `0x6DE1B7DFF88BCCBE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6DE1B7DFF88BCCBE`
/// - C++ signature: `void _0x6DE1B7DFF88BCCBE(int p0, Vector3 p1)`
#[doc(alias = "_0x6DE1B7DFF88BCCBE")]
#[doc(alias = "N_0x6DE1B7DFF88BCCBE")]
#[inline]
pub fn _0x6de1b7dff88bccbe(p0: i32, p1: Vector3) {
    invoke(0x6DE1B7DFF88BCCBE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x6FA839AEDCE7E1F0` — Native ID `0x6FA839AEDCE7E1F0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6FA839AEDCE7E1F0`
/// - C++ signature: `void _0x6FA839AEDCE7E1F0(BOOL p0)`
#[doc(alias = "_0x6FA839AEDCE7E1F0")]
#[doc(alias = "N_0x6FA839AEDCE7E1F0")]
#[inline]
pub fn _0x6fa839aedce7e1f0(p0: bool) {
    invoke(0x6FA839AEDCE7E1F0, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x6FB943AA32795E6E` — Native ID `0x6FB943AA32795E6E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6FB943AA32795E6E`
/// - C++ signature: `void _0x6FB943AA32795E6E(int p0, int p1)`
#[doc(alias = "_0x6FB943AA32795E6E")]
#[doc(alias = "N_0x6FB943AA32795E6E")]
#[inline]
pub fn _0x6fb943aa32795e6e(p0: i32, p1: i32) {
    invoke(0x6FB943AA32795E6E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x6FD083FFCF8D1155` — Native ID `0x6FD083FFCF8D1155` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6FD083FFCF8D1155`
/// - C++ signature: `int _0x6FD083FFCF8D1155(Hash p0)`
#[doc(alias = "_0x6FD083FFCF8D1155")]
#[doc(alias = "N_0x6FD083FFCF8D1155")]
#[inline]
pub fn _0x6fd083ffcf8d1155(p0: Hash) -> i32 {
    invoke(0x6FD083FFCF8D1155, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x7042B9CCAD69C9EC` — Native ID `0x7042B9CCAD69C9EC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7042B9CCAD69C9EC`
/// - C++ signature: `void _0x7042B9CCAD69C9EC(int p0, BOOL p1)`
#[doc(alias = "_0x7042B9CCAD69C9EC")]
#[doc(alias = "N_0x7042B9CCAD69C9EC")]
#[inline]
pub fn _0x7042b9ccad69c9ec(p0: i32, p1: bool) {
    invoke(0x7042B9CCAD69C9EC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x738CECCD5D3E098C` — Native ID `0x738CECCD5D3E098C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x738CECCD5D3E098C`
/// - C++ signature: `void _0x738CECCD5D3E098C(int p0, Any p1)`
#[doc(alias = "_0x738CECCD5D3E098C")]
#[doc(alias = "N_0x738CECCD5D3E098C")]
#[inline]
pub fn _0x738ceccd5d3e098c(p0: i32, p1: Any) {
    invoke(0x738CECCD5D3E098C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x74C5D2DAF356C98E` — Native ID `0x74C5D2DAF356C98E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x74C5D2DAF356C98E`
/// - C++ signature: `void _0x74C5D2DAF356C98E(Entity p0, int p1, float p2)`
#[doc(alias = "_0x74C5D2DAF356C98E")]
#[doc(alias = "N_0x74C5D2DAF356C98E")]
#[inline]
pub fn _0x74c5d2daf356c98e(p0: Entity, p1: i32, p2: f32) {
    invoke(0x74C5D2DAF356C98E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x760409C0C75079C0` — Native ID `0x760409C0C75079C0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x760409C0C75079C0`
/// - C++ signature: `BOOL _0x760409C0C75079C0()`
#[doc(alias = "_0x760409C0C75079C0")]
#[doc(alias = "N_0x760409C0C75079C0")]
#[inline]
pub fn _0x760409c0c75079c0() -> bool {
    invoke(0x760409C0C75079C0, |_| {})
}

/// `PLAYER::_0x77F2547ADB18F370` — Native ID `0x77F2547ADB18F370` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x77F2547ADB18F370`
/// - C++ signature: `void _0x77F2547ADB18F370(int p0, float p1)`
#[doc(alias = "_0x77F2547ADB18F370")]
#[doc(alias = "N_0x77F2547ADB18F370")]
#[inline]
pub fn _0x77f2547adb18f370(p0: i32, p1: f32) {
    invoke(0x77F2547ADB18F370, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x77F6F7E56E58787C` — Native ID `0x77F6F7E56E58787C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x77F6F7E56E58787C`
/// - C++ signature: `int _0x77F6F7E56E58787C()`
#[doc(alias = "_0x77F6F7E56E58787C")]
#[doc(alias = "N_0x77F6F7E56E58787C")]
#[inline]
pub fn _0x77f6f7e56e58787c() -> i32 {
    invoke(0x77F6F7E56E58787C, |_| {})
}

/// `PLAYER::_0x78E472443269B83F` — Native ID `0x78E472443269B83F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x78E472443269B83F`
/// - C++ signature: `BOOL _0x78E472443269B83F(int p0, Vector3 p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x78E472443269B83F")]
#[doc(alias = "N_0x78E472443269B83F")]
#[inline]
pub fn _0x78e472443269b83f(p0: i32, p1: Vector3, p2: bool, p3: bool) -> bool {
    invoke(0x78E472443269B83F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x78EDA3613BACC1C1` — Native ID `0x78EDA3613BACC1C1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x78EDA3613BACC1C1`
/// - C++ signature: `void _0x78EDA3613BACC1C1(float p0)`
#[doc(alias = "_0x78EDA3613BACC1C1")]
#[doc(alias = "N_0x78EDA3613BACC1C1")]
#[inline]
pub fn _0x78eda3613bacc1c1(p0: f32) {
    invoke(0x78EDA3613BACC1C1, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x792FBBF0DA35D0F9` — Native ID `0x792FBBF0DA35D0F9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x792FBBF0DA35D0F9`
/// - C++ signature: `void _0x792FBBF0DA35D0F9()`
#[doc(alias = "_0x792FBBF0DA35D0F9")]
#[doc(alias = "N_0x792FBBF0DA35D0F9")]
#[inline]
pub fn _0x792fbbf0da35d0f9() {
    invoke(0x792FBBF0DA35D0F9, |_| {})
}

/// `PLAYER::_0x7BD20023EF9828A2` — Native ID `0x7BD20023EF9828A2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7BD20023EF9828A2`
/// - C++ signature: `Entity _0x7BD20023EF9828A2(int p0, int p1, int p2)`
#[doc(alias = "_0x7BD20023EF9828A2")]
#[doc(alias = "N_0x7BD20023EF9828A2")]
#[inline]
pub fn _0x7bd20023ef9828a2(p0: i32, p1: i32, p2: i32) -> Entity {
    invoke(0x7BD20023EF9828A2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x7BEA0023BBB4007C` — Native ID `0x7BEA0023BBB4007C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7BEA0023BBB4007C`
/// - C++ signature: `int _0x7BEA0023BBB4007C(int p0)`
#[doc(alias = "_0x7BEA0023BBB4007C")]
#[doc(alias = "N_0x7BEA0023BBB4007C")]
#[inline]
pub fn _0x7bea0023bbb4007c(p0: i32) -> i32 {
    invoke(0x7BEA0023BBB4007C, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x7C0C547C04BDE545` — Native ID `0x7C0C547C04BDE545` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7C0C547C04BDE545`
/// - C++ signature: `void _0x7C0C547C04BDE545(int p0, BOOL p1)`
#[doc(alias = "_0x7C0C547C04BDE545")]
#[doc(alias = "N_0x7C0C547C04BDE545")]
#[inline]
pub fn _0x7c0c547c04bde545(p0: i32, p1: bool) {
    invoke(0x7C0C547C04BDE545, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x7C8D371B53AD0347` — Native ID `0x7C8D371B53AD0347` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7C8D371B53AD0347`
/// - C++ signature: `BOOL _0x7C8D371B53AD0347(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0x7C8D371B53AD0347")]
#[doc(alias = "N_0x7C8D371B53AD0347")]
#[inline]
pub fn _0x7c8d371b53ad0347(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0x7C8D371B53AD0347, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x7CFBFA5CE1F132D0` — Native ID `0x7CFBFA5CE1F132D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7CFBFA5CE1F132D0`
/// - C++ signature: `void _0x7CFBFA5CE1F132D0(float p0)`
#[doc(alias = "_0x7CFBFA5CE1F132D0")]
#[doc(alias = "N_0x7CFBFA5CE1F132D0")]
#[inline]
pub fn _0x7cfbfa5ce1f132d0(p0: f32) {
    invoke(0x7CFBFA5CE1F132D0, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x7EB0DE33FDE2E64E` — Native ID `0x7EB0DE33FDE2E64E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7EB0DE33FDE2E64E`
/// - C++ signature: `void _0x7EB0DE33FDE2E64E(int p0, float p1)`
#[doc(alias = "_0x7EB0DE33FDE2E64E")]
#[doc(alias = "N_0x7EB0DE33FDE2E64E")]
#[inline]
pub fn _0x7eb0de33fde2e64e(p0: i32, p1: f32) {
    invoke(0x7EB0DE33FDE2E64E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x7EC277E8679C958F` — Native ID `0x7EC277E8679C958F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7EC277E8679C958F`
/// - C++ signature: `void _0x7EC277E8679C958F(Hash p0, BOOL p1)`
#[doc(alias = "_0x7EC277E8679C958F")]
#[doc(alias = "N_0x7EC277E8679C958F")]
#[inline]
pub fn _0x7ec277e8679c958f(p0: Hash, p1: bool) {
    invoke(0x7EC277E8679C958F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x7F915646B0FA53CA` — Native ID `0x7F915646B0FA53CA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7F915646B0FA53CA`
/// - C++ signature: `void _0x7F915646B0FA53CA(int p0, float p1)`
#[doc(alias = "_0x7F915646B0FA53CA")]
#[doc(alias = "N_0x7F915646B0FA53CA")]
#[inline]
pub fn _0x7f915646b0fa53ca(p0: i32, p1: f32) {
    invoke(0x7F915646B0FA53CA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x7FB384F8DD8F14DF` — Native ID `0x7FB384F8DD8F14DF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7FB384F8DD8F14DF`
/// - C++ signature: `void _0x7FB384F8DD8F14DF(int p0, BOOL p1)`
#[doc(alias = "_0x7FB384F8DD8F14DF")]
#[doc(alias = "N_0x7FB384F8DD8F14DF")]
#[inline]
pub fn _0x7fb384f8dd8f14df(p0: i32, p1: bool) {
    invoke(0x7FB384F8DD8F14DF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x7FDE211BF54D8DD8` — Native ID `0x7FDE211BF54D8DD8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7FDE211BF54D8DD8`
/// - C++ signature: `BOOL _0x7FDE211BF54D8DD8()`
#[doc(alias = "_0x7FDE211BF54D8DD8")]
#[doc(alias = "N_0x7FDE211BF54D8DD8")]
#[inline]
pub fn _0x7fde211bf54d8dd8() -> bool {
    invoke(0x7FDE211BF54D8DD8, |_| {})
}

/// `PLAYER::_0x80354D9FD1E3C19F` — Native ID `0x80354D9FD1E3C19F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x80354D9FD1E3C19F`
/// - C++ signature: `int _0x80354D9FD1E3C19F(int p0, Vector3 p1, Entity p2, Vector3 p3, BOOL p4, BOOL p5, int p6, BOOL p7)`
#[doc(alias = "_0x80354D9FD1E3C19F")]
#[doc(alias = "N_0x80354D9FD1E3C19F")]
#[inline]
pub fn _0x80354d9fd1e3c19f(p0: i32, p1: Vector3, p2: Entity, p3: Vector3, p4: bool, p5: bool, p6: i32, p7: bool) -> i32 {
    invoke(0x80354D9FD1E3C19F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
        push_arg(args, &p7);
    })
}

/// `PLAYER::_0x80DAB6C990766F75` — Native ID `0x80DAB6C990766F75` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x80DAB6C990766F75`
/// - C++ signature: `BOOL _0x80DAB6C990766F75(Hash p0)`
#[doc(alias = "_0x80DAB6C990766F75")]
#[doc(alias = "N_0x80DAB6C990766F75")]
#[inline]
pub fn _0x80dab6c990766f75(p0: Hash) -> bool {
    invoke(0x80DAB6C990766F75, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x8157FC4FAB4EF884` — Native ID `0x8157FC4FAB4EF884` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8157FC4FAB4EF884`
/// - C++ signature: `void _0x8157FC4FAB4EF884(int p0, BOOL p1)`
#[doc(alias = "_0x8157FC4FAB4EF884")]
#[doc(alias = "N_0x8157FC4FAB4EF884")]
#[inline]
pub fn _0x8157fc4fab4ef884(p0: i32, p1: bool) {
    invoke(0x8157FC4FAB4EF884, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x81CF99FFBB51FFFD` — Native ID `0x81CF99FFBB51FFFD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x81CF99FFBB51FFFD`
/// - C++ signature: `BOOL _0x81CF99FFBB51FFFD()`
#[doc(alias = "_0x81CF99FFBB51FFFD")]
#[doc(alias = "N_0x81CF99FFBB51FFFD")]
#[inline]
pub fn _0x81cf99ffbb51fffd() -> bool {
    invoke(0x81CF99FFBB51FFFD, |_| {})
}

/// `PLAYER::_0x822CE9FAF9E9B7DE` — Native ID `0x822CE9FAF9E9B7DE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x822CE9FAF9E9B7DE`
/// - C++ signature: `BOOL _0x822CE9FAF9E9B7DE(BOOL p0)`
#[doc(alias = "_0x822CE9FAF9E9B7DE")]
#[doc(alias = "N_0x822CE9FAF9E9B7DE")]
#[inline]
pub fn _0x822ce9faf9e9b7de(p0: bool) -> bool {
    invoke(0x822CE9FAF9E9B7DE, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x838FC95D5910AAFA` — Native ID `0x838FC95D5910AAFA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x838FC95D5910AAFA`
/// - C++ signature: `BOOL _0x838FC95D5910AAFA(int p0, int p1, Any p2)`
#[doc(alias = "_0x838FC95D5910AAFA")]
#[doc(alias = "N_0x838FC95D5910AAFA")]
#[inline]
pub fn _0x838fc95d5910aafa(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x838FC95D5910AAFA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x83F2E001054E1B01` — Native ID `0x83F2E001054E1B01` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x83F2E001054E1B01`
/// - C++ signature: `void _0x83F2E001054E1B01(int p0, float p1)`
#[doc(alias = "_0x83F2E001054E1B01")]
#[doc(alias = "N_0x83F2E001054E1B01")]
#[inline]
pub fn _0x83f2e001054e1b01(p0: i32, p1: f32) {
    invoke(0x83F2E001054E1B01, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x8472E3D7B337BF50` — Native ID `0x8472E3D7B337BF50` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8472E3D7B337BF50`
/// - C++ signature: `void _0x8472E3D7B337BF50(int p0, BOOL p1)`
#[doc(alias = "_0x8472E3D7B337BF50")]
#[doc(alias = "N_0x8472E3D7B337BF50")]
#[inline]
pub fn _0x8472e3d7b337bf50(p0: i32, p1: bool) {
    invoke(0x8472E3D7B337BF50, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x85D46A373AFC11FC` — Native ID `0x85D46A373AFC11FC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x85D46A373AFC11FC`
/// - C++ signature: `void _0x85D46A373AFC11FC(int p0, Any p1)`
#[doc(alias = "_0x85D46A373AFC11FC")]
#[doc(alias = "N_0x85D46A373AFC11FC")]
#[inline]
pub fn _0x85d46a373afc11fc(p0: i32, p1: Any) {
    invoke(0x85D46A373AFC11FC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x86172DA55B3ACE36` — Native ID `0x86172DA55B3ACE36` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x86172DA55B3ACE36`
/// - C++ signature: `void _0x86172DA55B3ACE36(Entity p0)`
#[doc(alias = "_0x86172DA55B3ACE36")]
#[doc(alias = "N_0x86172DA55B3ACE36")]
#[inline]
pub fn _0x86172da55b3ace36(p0: Entity) {
    invoke(0x86172DA55B3ACE36, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x878AF648126F5AA0` — Native ID `0x878AF648126F5AA0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x878AF648126F5AA0`
/// - C++ signature: `void _0x878AF648126F5AA0(int p0, int p1)`
#[doc(alias = "_0x878AF648126F5AA0")]
#[doc(alias = "N_0x878AF648126F5AA0")]
#[inline]
pub fn _0x878af648126f5aa0(p0: i32, p1: i32) {
    invoke(0x878AF648126F5AA0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x87AEEACD9CD27646` — Native ID `0x87AEEACD9CD27646` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x87AEEACD9CD27646`
/// - C++ signature: `void _0x87AEEACD9CD27646(Hash p0, int p1)`
#[doc(alias = "_0x87AEEACD9CD27646")]
#[doc(alias = "N_0x87AEEACD9CD27646")]
#[inline]
pub fn _0x87aeeacd9cd27646(p0: Hash, p1: i32) {
    invoke(0x87AEEACD9CD27646, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x8858FA4DABAF01CF` — Native ID `0x8858FA4DABAF01CF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8858FA4DABAF01CF`
/// - C++ signature: `void _0x8858FA4DABAF01CF(int p0, int p1, float p2, float p3)`
#[doc(alias = "_0x8858FA4DABAF01CF")]
#[doc(alias = "N_0x8858FA4DABAF01CF")]
#[inline]
pub fn _0x8858fa4dabaf01cf(p0: i32, p1: i32, p2: f32, p3: f32) {
    invoke(0x8858FA4DABAF01CF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x8A31B74018B9ED44` — Native ID `0x8A31B74018B9ED44` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8A31B74018B9ED44`
/// - C++ signature: `void _0x8A31B74018B9ED44(int p0, BOOL p1)`
#[doc(alias = "_0x8A31B74018B9ED44")]
#[doc(alias = "N_0x8A31B74018B9ED44")]
#[inline]
pub fn _0x8a31b74018b9ed44(p0: i32, p1: bool) {
    invoke(0x8A31B74018B9ED44, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x8A98AA610C184525` — Native ID `0x8A98AA610C184525` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8A98AA610C184525`
/// - C++ signature: `void _0x8A98AA610C184525(int p0, Any p1)`
#[doc(alias = "_0x8A98AA610C184525")]
#[doc(alias = "N_0x8A98AA610C184525")]
#[inline]
pub fn _0x8a98aa610c184525(p0: i32, p1: Any) {
    invoke(0x8A98AA610C184525, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x8BA5CC8DCA89ED52` — Native ID `0x8BA5CC8DCA89ED52` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8BA5CC8DCA89ED52`
/// - C++ signature: `BOOL _0x8BA5CC8DCA89ED52(int p0)`
#[doc(alias = "_0x8BA5CC8DCA89ED52")]
#[doc(alias = "N_0x8BA5CC8DCA89ED52")]
#[inline]
pub fn _0x8ba5cc8dca89ed52(p0: i32) -> bool {
    invoke(0x8BA5CC8DCA89ED52, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x8C7E3B143C915291` — Native ID `0x8C7E3B143C915291` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8C7E3B143C915291`
/// - C++ signature: `BOOL _0x8C7E3B143C915291(int p0, Any p1)`
#[doc(alias = "_0x8C7E3B143C915291")]
#[doc(alias = "N_0x8C7E3B143C915291")]
#[inline]
pub fn _0x8c7e3b143c915291(p0: i32, p1: Any) -> bool {
    invoke(0x8C7E3B143C915291, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x8D5494F147225499` — Native ID `0x8D5494F147225499` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8D5494F147225499`
/// - C++ signature: `void _0x8D5494F147225499(int p0, BOOL p1)`
#[doc(alias = "_0x8D5494F147225499")]
#[doc(alias = "N_0x8D5494F147225499")]
#[inline]
pub fn _0x8d5494f147225499(p0: i32, p1: bool) {
    invoke(0x8D5494F147225499, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x8E7E5529D775CC9F` — Native ID `0x8E7E5529D775CC9F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8E7E5529D775CC9F`
/// - C++ signature: `int _0x8E7E5529D775CC9F(int p0)`
#[doc(alias = "_0x8E7E5529D775CC9F")]
#[doc(alias = "N_0x8E7E5529D775CC9F")]
#[inline]
pub fn _0x8e7e5529d775cc9f(p0: i32) -> i32 {
    invoke(0x8E7E5529D775CC9F, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x8F65275C99A73674` — Native ID `0x8F65275C99A73674` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F65275C99A73674`
/// - C++ signature: `BOOL _0x8F65275C99A73674(int p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x8F65275C99A73674")]
#[doc(alias = "N_0x8F65275C99A73674")]
#[inline]
pub fn _0x8f65275c99a73674(p0: i32, p1: i32, p2: bool, p3: bool) -> bool {
    invoke(0x8F65275C99A73674, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0x90E741FD01D39097` — Native ID `0x90E741FD01D39097` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x90E741FD01D39097`
/// - C++ signature: `float _0x90E741FD01D39097()`
#[doc(alias = "_0x90E741FD01D39097")]
#[doc(alias = "N_0x90E741FD01D39097")]
#[inline]
pub fn _0x90e741fd01d39097() -> f32 {
    invoke(0x90E741FD01D39097, |_| {})
}

/// `PLAYER::_0x91076E7ED67819C1` — Native ID `0x91076E7ED67819C1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x91076E7ED67819C1`
/// - C++ signature: `void _0x91076E7ED67819C1(int p0)`
#[doc(alias = "_0x91076E7ED67819C1")]
#[doc(alias = "N_0x91076E7ED67819C1")]
#[inline]
pub fn _0x91076e7ed67819c1(p0: i32) {
    invoke(0x91076E7ED67819C1, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x924B1FEF0B26A913` — Native ID `0x924B1FEF0B26A913` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x924B1FEF0B26A913`
/// - C++ signature: `void _0x924B1FEF0B26A913(BOOL p0, int p1)`
#[doc(alias = "_0x924B1FEF0B26A913")]
#[doc(alias = "N_0x924B1FEF0B26A913")]
#[inline]
pub fn _0x924b1fef0b26a913(p0: bool, p1: i32) {
    invoke(0x924B1FEF0B26A913, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x930F936E10AE013E` — Native ID `0x930F936E10AE013E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x930F936E10AE013E`
/// - C++ signature: `BOOL _0x930F936E10AE013E(int p0)`
#[doc(alias = "_0x930F936E10AE013E")]
#[doc(alias = "N_0x930F936E10AE013E")]
#[inline]
pub fn _0x930f936e10ae013e(p0: i32) -> bool {
    invoke(0x930F936E10AE013E, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x948B0AEE2B0AB789` — Native ID `0x948B0AEE2B0AB789` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x948B0AEE2B0AB789`
/// - C++ signature: `void _0x948B0AEE2B0AB789(int p0, int p1, int p2)`
#[doc(alias = "_0x948B0AEE2B0AB789")]
#[doc(alias = "N_0x948B0AEE2B0AB789")]
#[inline]
pub fn _0x948b0aee2b0ab789(p0: i32, p1: i32, p2: i32) {
    invoke(0x948B0AEE2B0AB789, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x96151F28F799DF19` — Native ID `0x96151F28F799DF19` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x96151F28F799DF19`
/// - C++ signature: `int _0x96151F28F799DF19(int p0, int p1)`
#[doc(alias = "_0x96151F28F799DF19")]
#[doc(alias = "N_0x96151F28F799DF19")]
#[inline]
pub fn _0x96151f28f799df19(p0: i32, p1: i32) -> i32 {
    invoke(0x96151F28F799DF19, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x96E1A749575028DD` — Native ID `0x96E1A749575028DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x96E1A749575028DD`
/// - C++ signature: `void _0x96E1A749575028DD(int p0, float p1)`
#[doc(alias = "_0x96E1A749575028DD")]
#[doc(alias = "N_0x96E1A749575028DD")]
#[inline]
pub fn _0x96e1a749575028dd(p0: i32, p1: f32) {
    invoke(0x96E1A749575028DD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x9716FF6D86EA6F24` — Native ID `0x9716FF6D86EA6F24` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9716FF6D86EA6F24`
/// - C++ signature: `void _0x9716FF6D86EA6F24(int p0, float p1)`
#[doc(alias = "_0x9716FF6D86EA6F24")]
#[doc(alias = "N_0x9716FF6D86EA6F24")]
#[inline]
pub fn _0x9716ff6d86ea6f24(p0: i32, p1: f32) {
    invoke(0x9716FF6D86EA6F24, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x985271180EE35A67` — Native ID `0x985271180EE35A67` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x985271180EE35A67`
/// - C++ signature: `void _0x985271180EE35A67(int p0, Any p1, int p2)`
#[doc(alias = "_0x985271180EE35A67")]
#[doc(alias = "N_0x985271180EE35A67")]
#[inline]
pub fn _0x985271180ee35a67(p0: i32, p1: Any, p2: i32) {
    invoke(0x985271180EE35A67, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x98DD4F2C716723DD` — Native ID `0x98DD4F2C716723DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x98DD4F2C716723DD`
/// - C++ signature: `BOOL _0x98DD4F2C716723DD(int p0, int p1)`
#[doc(alias = "_0x98DD4F2C716723DD")]
#[doc(alias = "N_0x98DD4F2C716723DD")]
#[inline]
pub fn _0x98dd4f2c716723dd(p0: i32, p1: i32) -> bool {
    invoke(0x98DD4F2C716723DD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x99F1DCCA3222B48B` — Native ID `0x99F1DCCA3222B48B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x99F1DCCA3222B48B`
/// - C++ signature: `void _0x99F1DCCA3222B48B(int p0, int p1, int p2)`
#[doc(alias = "_0x99F1DCCA3222B48B")]
#[doc(alias = "N_0x99F1DCCA3222B48B")]
#[inline]
pub fn _0x99f1dcca3222b48b(p0: i32, p1: i32, p2: i32) {
    invoke(0x99F1DCCA3222B48B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x9A558B3E4F762C70` — Native ID `0x9A558B3E4F762C70` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9A558B3E4F762C70`
/// - C++ signature: `void _0x9A558B3E4F762C70(int p0, int p1, BOOL p2)`
#[doc(alias = "_0x9A558B3E4F762C70")]
#[doc(alias = "N_0x9A558B3E4F762C70")]
#[inline]
pub fn _0x9a558b3e4f762c70(p0: i32, p1: i32, p2: bool) {
    invoke(0x9A558B3E4F762C70, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x9A6A856B3A41D3AB` — Native ID `0x9A6A856B3A41D3AB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9A6A856B3A41D3AB`
/// - C++ signature: `void _0x9A6A856B3A41D3AB(BOOL p0)`
#[doc(alias = "_0x9A6A856B3A41D3AB")]
#[doc(alias = "N_0x9A6A856B3A41D3AB")]
#[inline]
pub fn _0x9a6a856b3a41d3ab(p0: bool) {
    invoke(0x9A6A856B3A41D3AB, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x9AFBCFD872BA77EC` — Native ID `0x9AFBCFD872BA77EC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9AFBCFD872BA77EC`
/// - C++ signature: `void _0x9AFBCFD872BA77EC(int p0, Any p1)`
#[doc(alias = "_0x9AFBCFD872BA77EC")]
#[doc(alias = "N_0x9AFBCFD872BA77EC")]
#[inline]
pub fn _0x9afbcfd872ba77ec(p0: i32, p1: Any) {
    invoke(0x9AFBCFD872BA77EC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x9BC489587F2FAA6A` — Native ID `0x9BC489587F2FAA6A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9BC489587F2FAA6A`
/// - C++ signature: `void _0x9BC489587F2FAA6A(Vector3 p0, float p1, BOOL p2)`
#[doc(alias = "_0x9BC489587F2FAA6A")]
#[doc(alias = "N_0x9BC489587F2FAA6A")]
#[inline]
pub fn _0x9bc489587f2faa6a(p0: Vector3, p1: f32, p2: bool) {
    invoke(0x9BC489587F2FAA6A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x9CC6DDA5C7E2C82E` — Native ID `0x9CC6DDA5C7E2C82E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9CC6DDA5C7E2C82E`
/// - C++ signature: `void _0x9CC6DDA5C7E2C82E(int p0, Any p1)`
#[doc(alias = "_0x9CC6DDA5C7E2C82E")]
#[doc(alias = "N_0x9CC6DDA5C7E2C82E")]
#[inline]
pub fn _0x9cc6dda5c7e2c82e(p0: i32, p1: Any) {
    invoke(0x9CC6DDA5C7E2C82E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x9CDD08BFDE9ED873` — Native ID `0x9CDD08BFDE9ED873` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9CDD08BFDE9ED873`
/// - C++ signature: `void _0x9CDD08BFDE9ED873(Hash p0, int p1, int p2, int p3, int p4, int p5)`
#[doc(alias = "_0x9CDD08BFDE9ED873")]
#[doc(alias = "N_0x9CDD08BFDE9ED873")]
#[inline]
pub fn _0x9cdd08bfde9ed873(p0: Hash, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32) {
    invoke(0x9CDD08BFDE9ED873, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PLAYER::_0x9D082B7562BFD308` — Native ID `0x9D082B7562BFD308` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9D082B7562BFD308`
/// - C++ signature: `void _0x9D082B7562BFD308(int p0, Any p1)`
#[doc(alias = "_0x9D082B7562BFD308")]
#[doc(alias = "N_0x9D082B7562BFD308")]
#[inline]
pub fn _0x9d082b7562bfd308(p0: i32, p1: Any) {
    invoke(0x9D082B7562BFD308, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x9D6986B2C94D16FD` — Native ID `0x9D6986B2C94D16FD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9D6986B2C94D16FD`
/// - C++ signature: `void _0x9D6986B2C94D16FD(int p0)`
#[doc(alias = "_0x9D6986B2C94D16FD")]
#[doc(alias = "N_0x9D6986B2C94D16FD")]
#[inline]
pub fn _0x9d6986b2c94d16fd(p0: i32) {
    invoke(0x9D6986B2C94D16FD, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0x9E4F889A82485E21` — Native ID `0x9E4F889A82485E21` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9E4F889A82485E21`
/// - C++ signature: `Any _0x9E4F889A82485E21(int p0, Any p1, int p2)`
#[doc(alias = "_0x9E4F889A82485E21")]
#[doc(alias = "N_0x9E4F889A82485E21")]
#[inline]
pub fn _0x9e4f889a82485e21(p0: i32, p1: Any, p2: i32) -> Any {
    invoke(0x9E4F889A82485E21, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0x9F27CDC3B3F9CCBF` — Native ID `0x9F27CDC3B3F9CCBF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9F27CDC3B3F9CCBF`
/// - C++ signature: `Any _0x9F27CDC3B3F9CCBF(Any p0, int p1)`
#[doc(alias = "_0x9F27CDC3B3F9CCBF")]
#[doc(alias = "N_0x9F27CDC3B3F9CCBF")]
#[inline]
pub fn _0x9f27cdc3b3f9ccbf(p0: Any, p1: i32) -> Any {
    invoke(0x9F27CDC3B3F9CCBF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0x9F9B421BBF06A4A4` — Native ID `0x9F9B421BBF06A4A4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9F9B421BBF06A4A4`
/// - C++ signature: `void _0x9F9B421BBF06A4A4(int p0, Any p1)`
#[doc(alias = "_0x9F9B421BBF06A4A4")]
#[doc(alias = "N_0x9F9B421BBF06A4A4")]
#[inline]
pub fn _0x9f9b421bbf06a4a4(p0: i32, p1: Any) {
    invoke(0x9F9B421BBF06A4A4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xA04DB08D465E063D` — Native ID `0xA04DB08D465E063D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA04DB08D465E063D`
/// - C++ signature: `BOOL _0xA04DB08D465E063D(int p0, Any p1)`
#[doc(alias = "_0xA04DB08D465E063D")]
#[doc(alias = "N_0xA04DB08D465E063D")]
#[inline]
pub fn _0xa04db08d465e063d(p0: i32, p1: Any) -> bool {
    invoke(0xA04DB08D465E063D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xA0FF88CCEB14A8C0` — Native ID `0xA0FF88CCEB14A8C0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA0FF88CCEB14A8C0`
/// - C++ signature: `void _0xA0FF88CCEB14A8C0(int p0, Any p1)`
#[doc(alias = "_0xA0FF88CCEB14A8C0")]
#[doc(alias = "N_0xA0FF88CCEB14A8C0")]
#[inline]
pub fn _0xa0ff88cceb14a8c0(p0: i32, p1: Any) {
    invoke(0xA0FF88CCEB14A8C0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xA124491FF5466661` — Native ID `0xA124491FF5466661` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA124491FF5466661`
/// - C++ signature: `void _0xA124491FF5466661()`
#[doc(alias = "_0xA124491FF5466661")]
#[doc(alias = "N_0xA124491FF5466661")]
#[inline]
pub fn _0xa124491ff5466661() {
    invoke(0xA124491FF5466661, |_| {})
}

/// `PLAYER::_0xA165B007F6008060` — Native ID `0xA165B007F6008060` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA165B007F6008060`
/// - C++ signature: `int _0xA165B007F6008060(int p0)`
#[doc(alias = "_0xA165B007F6008060")]
#[doc(alias = "N_0xA165B007F6008060")]
#[inline]
pub fn _0xa165b007f6008060(p0: i32) -> i32 {
    invoke(0xA165B007F6008060, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xA39FA4DD3F91F338` — Native ID `0xA39FA4DD3F91F338` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA39FA4DD3F91F338`
/// - C++ signature: `void _0xA39FA4DD3F91F338(int p0)`
#[doc(alias = "_0xA39FA4DD3F91F338")]
#[doc(alias = "N_0xA39FA4DD3F91F338")]
#[inline]
pub fn _0xa39fa4dd3f91f338(p0: i32) {
    invoke(0xA39FA4DD3F91F338, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xA490FD69BDBE9F54` — Native ID `0xA490FD69BDBE9F54` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA490FD69BDBE9F54`
/// - C++ signature: `BOOL _0xA490FD69BDBE9F54(int p0)`
#[doc(alias = "_0xA490FD69BDBE9F54")]
#[doc(alias = "N_0xA490FD69BDBE9F54")]
#[inline]
pub fn _0xa490fd69bdbe9f54(p0: i32) -> bool {
    invoke(0xA490FD69BDBE9F54, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xA4C7A256FEF781ED` — Native ID `0xA4C7A256FEF781ED` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA4C7A256FEF781ED`
/// - C++ signature: `BOOL _0xA4C7A256FEF781ED()`
#[doc(alias = "_0xA4C7A256FEF781ED")]
#[doc(alias = "N_0xA4C7A256FEF781ED")]
#[inline]
pub fn _0xa4c7a256fef781ed() -> bool {
    invoke(0xA4C7A256FEF781ED, |_| {})
}

/// `PLAYER::_0xA60F156AFF14261A` — Native ID `0xA60F156AFF14261A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA60F156AFF14261A`
/// - C++ signature: `void _0xA60F156AFF14261A(int p0, BOOL p1)`
#[doc(alias = "_0xA60F156AFF14261A")]
#[doc(alias = "N_0xA60F156AFF14261A")]
#[inline]
pub fn _0xa60f156aff14261a(p0: i32, p1: bool) {
    invoke(0xA60F156AFF14261A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xA70D7ED4A603BE28` — Native ID `0xA70D7ED4A603BE28` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA70D7ED4A603BE28`
/// - C++ signature: `BOOL _0xA70D7ED4A603BE28(int p0, Hash p1, Any p2)`
#[doc(alias = "_0xA70D7ED4A603BE28")]
#[doc(alias = "N_0xA70D7ED4A603BE28")]
#[inline]
pub fn _0xa70d7ed4a603be28(p0: i32, p1: Hash, p2: Any) -> bool {
    invoke(0xA70D7ED4A603BE28, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xA879DC766CAD02DF` — Native ID `0xA879DC766CAD02DF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA879DC766CAD02DF`
/// - C++ signature: `BOOL _0xA879DC766CAD02DF(int p0, int p1, Any p2)`
#[doc(alias = "_0xA879DC766CAD02DF")]
#[doc(alias = "N_0xA879DC766CAD02DF")]
#[inline]
pub fn _0xa879dc766cad02df(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xA879DC766CAD02DF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xA8EB713BC9EADFD5` — Native ID `0xA8EB713BC9EADFD5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA8EB713BC9EADFD5`
/// - C++ signature: `void _0xA8EB713BC9EADFD5(int p0, int p1)`
#[doc(alias = "_0xA8EB713BC9EADFD5")]
#[doc(alias = "N_0xA8EB713BC9EADFD5")]
#[inline]
pub fn _0xa8eb713bc9eadfd5(p0: i32, p1: i32) {
    invoke(0xA8EB713BC9EADFD5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xA99AE56F6F8C13AB` — Native ID `0xA99AE56F6F8C13AB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA99AE56F6F8C13AB`
/// - C++ signature: `void _0xA99AE56F6F8C13AB(int p0, Entity p1)`
#[doc(alias = "_0xA99AE56F6F8C13AB")]
#[doc(alias = "N_0xA99AE56F6F8C13AB")]
#[inline]
pub fn _0xa99ae56f6f8c13ab(p0: i32, p1: Entity) {
    invoke(0xA99AE56F6F8C13AB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xA9E47CBABF8E33DD` — Native ID `0xA9E47CBABF8E33DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA9E47CBABF8E33DD`
/// - C++ signature: `void _0xA9E47CBABF8E33DD(BOOL p0)`
#[doc(alias = "_0xA9E47CBABF8E33DD")]
#[doc(alias = "N_0xA9E47CBABF8E33DD")]
#[inline]
pub fn _0xa9e47cbabf8e33dd(p0: bool) {
    invoke(0xA9E47CBABF8E33DD, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xAA91E3E128F036AA` — Native ID `0xAA91E3E128F036AA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAA91E3E128F036AA`
/// - C++ signature: `Any _0xAA91E3E128F036AA()`
#[doc(alias = "_0xAA91E3E128F036AA")]
#[doc(alias = "N_0xAA91E3E128F036AA")]
#[inline]
pub fn _0xaa91e3e128f036aa() -> Any {
    invoke(0xAA91E3E128F036AA, |_| {})
}

/// `PLAYER::_0xAAA541CDE20D92EE` — Native ID `0xAAA541CDE20D92EE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAAA541CDE20D92EE`
/// - C++ signature: `BOOL _0xAAA541CDE20D92EE()`
#[doc(alias = "_0xAAA541CDE20D92EE")]
#[doc(alias = "N_0xAAA541CDE20D92EE")]
#[inline]
pub fn _0xaaa541cde20d92ee() -> bool {
    invoke(0xAAA541CDE20D92EE, |_| {})
}

/// `PLAYER::_0xAAB1DA038E5C18C0` — Native ID `0xAAB1DA038E5C18C0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAAB1DA038E5C18C0`
/// - C++ signature: `Any _0xAAB1DA038E5C18C0(Entity p0, int p1, int p2, Any p3, int p4)`
#[doc(alias = "_0xAAB1DA038E5C18C0")]
#[doc(alias = "N_0xAAB1DA038E5C18C0")]
#[inline]
pub fn _0xaab1da038e5c18c0(p0: Entity, p1: i32, p2: i32, p3: Any, p4: i32) -> Any {
    invoke(0xAAB1DA038E5C18C0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::_0xABFD1F427D5D3214` — Native ID `0xABFD1F427D5D3214` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xABFD1F427D5D3214`
/// - C++ signature: `void _0xABFD1F427D5D3214(int p0)`
#[doc(alias = "_0xABFD1F427D5D3214")]
#[doc(alias = "N_0xABFD1F427D5D3214")]
#[inline]
pub fn _0xabfd1f427d5d3214(p0: i32) {
    invoke(0xABFD1F427D5D3214, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xAC416AA38CE5CC87` — Native ID `0xAC416AA38CE5CC87` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAC416AA38CE5CC87`
/// - C++ signature: `void _0xAC416AA38CE5CC87(int p0, Entity p1, Any p2)`
#[doc(alias = "_0xAC416AA38CE5CC87")]
#[doc(alias = "N_0xAC416AA38CE5CC87")]
#[inline]
pub fn _0xac416aa38ce5cc87(p0: i32, p1: Entity, p2: Any) {
    invoke(0xAC416AA38CE5CC87, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xAC4EF8F92E5C040C` — Native ID `0xAC4EF8F92E5C040C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAC4EF8F92E5C040C`
/// - C++ signature: `Any _0xAC4EF8F92E5C040C(int p0, int p1, BOOL p2, Any p3, int p4)`
#[doc(alias = "_0xAC4EF8F92E5C040C")]
#[doc(alias = "N_0xAC4EF8F92E5C040C")]
#[inline]
pub fn _0xac4ef8f92e5c040c(p0: i32, p1: i32, p2: bool, p3: Any, p4: i32) -> Any {
    invoke(0xAC4EF8F92E5C040C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::_0xAE02983B35A67F71` — Native ID `0xAE02983B35A67F71` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAE02983B35A67F71`
/// - C++ signature: `void _0xAE02983B35A67F71(int p0, Entity p1, Any p2)`
#[doc(alias = "_0xAE02983B35A67F71")]
#[doc(alias = "N_0xAE02983B35A67F71")]
#[inline]
pub fn _0xae02983b35a67f71(p0: i32, p1: Entity, p2: Any) {
    invoke(0xAE02983B35A67F71, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xAE493F570ABD521B` — Native ID `0xAE493F570ABD521B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAE493F570ABD521B`
/// - C++ signature: `void _0xAE493F570ABD521B(int p0)`
#[doc(alias = "_0xAE493F570ABD521B")]
#[doc(alias = "N_0xAE493F570ABD521B")]
#[inline]
pub fn _0xae493f570abd521b(p0: i32) {
    invoke(0xAE493F570ABD521B, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xAFEFEECB03608D2A` — Native ID `0xAFEFEECB03608D2A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAFEFEECB03608D2A`
/// - C++ signature: `Entity _0xAFEFEECB03608D2A(int p0, int p1)`
#[doc(alias = "_0xAFEFEECB03608D2A")]
#[doc(alias = "N_0xAFEFEECB03608D2A")]
#[inline]
pub fn _0xafefeecb03608d2a(p0: i32, p1: i32) -> Entity {
    invoke(0xAFEFEECB03608D2A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xB0376315DFDECD2D` — Native ID `0xB0376315DFDECD2D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB0376315DFDECD2D`
/// - C++ signature: `BOOL _0xB0376315DFDECD2D(int p0, int p1, Any p2)`
#[doc(alias = "_0xB0376315DFDECD2D")]
#[doc(alias = "N_0xB0376315DFDECD2D")]
#[inline]
pub fn _0xb0376315dfdecd2d(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xB0376315DFDECD2D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xB25C555AF7717B77` — Native ID `0xB25C555AF7717B77` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB25C555AF7717B77`
/// - C++ signature: `Hash _0xB25C555AF7717B77(Entity p0)`
#[doc(alias = "_0xB25C555AF7717B77")]
#[doc(alias = "N_0xB25C555AF7717B77")]
#[inline]
pub fn _0xb25c555af7717b77(p0: Entity) -> Hash {
    invoke(0xB25C555AF7717B77, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xB330F335BBABBCF7` — Native ID `0xB330F335BBABBCF7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB330F335BBABBCF7`
/// - C++ signature: `Any _0xB330F335BBABBCF7(int p0)`
#[doc(alias = "_0xB330F335BBABBCF7")]
#[doc(alias = "N_0xB330F335BBABBCF7")]
#[inline]
pub fn _0xb330f335bbabbcf7(p0: i32) -> Any {
    invoke(0xB330F335BBABBCF7, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xB38E458478468B1A` — Native ID `0xB38E458478468B1A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB38E458478468B1A`
/// - C++ signature: `void _0xB38E458478468B1A(Entity p0, BOOL p1)`
#[doc(alias = "_0xB38E458478468B1A")]
#[doc(alias = "N_0xB38E458478468B1A")]
#[inline]
pub fn _0xb38e458478468b1a(p0: Entity, p1: bool) {
    invoke(0xB38E458478468B1A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xB448D91A495F1B5F` — Native ID `0xB448D91A495F1B5F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB448D91A495F1B5F`
/// - C++ signature: `void _0xB448D91A495F1B5F()`
#[doc(alias = "_0xB448D91A495F1B5F")]
#[doc(alias = "N_0xB448D91A495F1B5F")]
#[inline]
pub fn _0xb448d91a495f1b5f() {
    invoke(0xB448D91A495F1B5F, |_| {})
}

/// `PLAYER::_0xB47AFE1F79A7F3AB` — Native ID `0xB47AFE1F79A7F3AB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB47AFE1F79A7F3AB`
/// - C++ signature: `void _0xB47AFE1F79A7F3AB(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0xB47AFE1F79A7F3AB")]
#[doc(alias = "N_0xB47AFE1F79A7F3AB")]
#[inline]
pub fn _0xb47afe1f79a7f3ab(p0: Entity, p1: bool, p2: bool) {
    invoke(0xB47AFE1F79A7F3AB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xB48A4EDED52CC46D` — Native ID `0xB48A4EDED52CC46D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB48A4EDED52CC46D`
/// - C++ signature: `BOOL _0xB48A4EDED52CC46D(int p0)`
#[doc(alias = "_0xB48A4EDED52CC46D")]
#[doc(alias = "N_0xB48A4EDED52CC46D")]
#[inline]
pub fn _0xb48a4eded52cc46d(p0: i32) -> bool {
    invoke(0xB48A4EDED52CC46D, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xB4C04754C63F26C5` — Native ID `0xB4C04754C63F26C5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB4C04754C63F26C5`
/// - C++ signature: `void _0xB4C04754C63F26C5(int p0, Vector3 p1, Entity p2, int p3)`
#[doc(alias = "_0xB4C04754C63F26C5")]
#[doc(alias = "N_0xB4C04754C63F26C5")]
#[inline]
pub fn _0xb4c04754c63f26c5(p0: i32, p1: Vector3, p2: Entity, p3: i32) {
    invoke(0xB4C04754C63F26C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0xB73A05ABFF4ED420` — Native ID `0xB73A05ABFF4ED420` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB73A05ABFF4ED420`
/// - C++ signature: `void _0xB73A05ABFF4ED420(int p0)`
#[doc(alias = "_0xB73A05ABFF4ED420")]
#[doc(alias = "N_0xB73A05ABFF4ED420")]
#[inline]
pub fn _0xb73a05abff4ed420(p0: i32) {
    invoke(0xB73A05ABFF4ED420, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xB75562FC1AFDD722` — Native ID `0xB75562FC1AFDD722` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB75562FC1AFDD722`
/// - C++ signature: `void _0xB75562FC1AFDD722(int p0, Entity p1, BOOL p2)`
#[doc(alias = "_0xB75562FC1AFDD722")]
#[doc(alias = "N_0xB75562FC1AFDD722")]
#[inline]
pub fn _0xb75562fc1afdd722(p0: i32, p1: Entity, p2: bool) {
    invoke(0xB75562FC1AFDD722, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xB7B70316C9EB9659` — Native ID `0xB7B70316C9EB9659` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB7B70316C9EB9659`
/// - C++ signature: `void _0xB7B70316C9EB9659(int p0)`
#[doc(alias = "_0xB7B70316C9EB9659")]
#[doc(alias = "N_0xB7B70316C9EB9659")]
#[inline]
pub fn _0xb7b70316c9eb9659(p0: i32) {
    invoke(0xB7B70316C9EB9659, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xB916583434FD0762` — Native ID `0xB916583434FD0762` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB916583434FD0762`
/// - C++ signature: `void _0xB916583434FD0762(int p0, float p1)`
#[doc(alias = "_0xB916583434FD0762")]
#[doc(alias = "N_0xB916583434FD0762")]
#[inline]
pub fn _0xb916583434fd0762(p0: i32, p1: f32) {
    invoke(0xB916583434FD0762, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xB97DFBC724BFCF47` — Native ID `0xB97DFBC724BFCF47` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB97DFBC724BFCF47`
/// - C++ signature: `void _0xB97DFBC724BFCF47(int p0)`
#[doc(alias = "_0xB97DFBC724BFCF47")]
#[doc(alias = "N_0xB97DFBC724BFCF47")]
#[inline]
pub fn _0xb97dfbc724bfcf47(p0: i32) {
    invoke(0xB97DFBC724BFCF47, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xB99A6A1A02BBBC84` — Native ID `0xB99A6A1A02BBBC84` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB99A6A1A02BBBC84`
/// - C++ signature: `void _0xB99A6A1A02BBBC84(BOOL p0)`
#[doc(alias = "_0xB99A6A1A02BBBC84")]
#[doc(alias = "N_0xB99A6A1A02BBBC84")]
#[inline]
pub fn _0xb99a6a1a02bbbc84(p0: bool) {
    invoke(0xB99A6A1A02BBBC84, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xB99BA0E3611EFFBB` — Native ID `0xB99BA0E3611EFFBB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB99BA0E3611EFFBB`
/// - C++ signature: `void _0xB99BA0E3611EFFBB(int p0, int p1)`
#[doc(alias = "_0xB99BA0E3611EFFBB")]
#[doc(alias = "N_0xB99BA0E3611EFFBB")]
#[inline]
pub fn _0xb99ba0e3611effbb(p0: i32, p1: i32) {
    invoke(0xB99BA0E3611EFFBB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xBA435D08165B8026` — Native ID `0xBA435D08165B8026` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBA435D08165B8026`
/// - C++ signature: `BOOL _0xBA435D08165B8026(int p0, int p1, Any p2)`
#[doc(alias = "_0xBA435D08165B8026")]
#[doc(alias = "N_0xBA435D08165B8026")]
#[inline]
pub fn _0xba435d08165b8026(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xBA435D08165B8026, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xBB8624235B4B2E37` — Native ID `0xBB8624235B4B2E37` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBB8624235B4B2E37`
/// - C++ signature: `BOOL _0xBB8624235B4B2E37(int p0, int p1, Any p2)`
#[doc(alias = "_0xBB8624235B4B2E37")]
#[doc(alias = "N_0xBB8624235B4B2E37")]
#[inline]
pub fn _0xbb8624235b4b2e37(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xBB8624235B4B2E37, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xBB8CF52675D3F118` — Native ID `0xBB8CF52675D3F118` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBB8CF52675D3F118`
/// - C++ signature: `void _0xBB8CF52675D3F118(Hash p0)`
#[doc(alias = "_0xBB8CF52675D3F118")]
#[doc(alias = "N_0xBB8CF52675D3F118")]
#[inline]
pub fn _0xbb8cf52675d3f118(p0: Hash) {
    invoke(0xBB8CF52675D3F118, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xBC6DD5B70B37AD93` — Native ID `0xBC6DD5B70B37AD93` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBC6DD5B70B37AD93`
/// - C++ signature: `void _0xBC6DD5B70B37AD93(int p0, float p1)`
#[doc(alias = "_0xBC6DD5B70B37AD93")]
#[doc(alias = "N_0xBC6DD5B70B37AD93")]
#[inline]
pub fn _0xbc6dd5b70b37ad93(p0: i32, p1: f32) {
    invoke(0xBC6DD5B70B37AD93, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xBC6E96708F707FD3` — Native ID `0xBC6E96708F707FD3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBC6E96708F707FD3`
/// - C++ signature: `void _0xBC6E96708F707FD3(int p0)`
#[doc(alias = "_0xBC6E96708F707FD3")]
#[doc(alias = "N_0xBC6E96708F707FD3")]
#[inline]
pub fn _0xbc6e96708f707fd3(p0: i32) {
    invoke(0xBC6E96708F707FD3, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xBEBA30120A24985E` — Native ID `0xBEBA30120A24985E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBEBA30120A24985E`
/// - C++ signature: `BOOL _0xBEBA30120A24985E(int p0)`
#[doc(alias = "_0xBEBA30120A24985E")]
#[doc(alias = "N_0xBEBA30120A24985E")]
#[inline]
pub fn _0xbeba30120a24985e(p0: i32) -> bool {
    invoke(0xBEBA30120A24985E, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xBECF73D91A46571D` — Native ID `0xBECF73D91A46571D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBECF73D91A46571D`
/// - C++ signature: `BOOL _0xBECF73D91A46571D(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0xBECF73D91A46571D")]
#[doc(alias = "N_0xBECF73D91A46571D")]
#[inline]
pub fn _0xbecf73d91a46571d(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0xBECF73D91A46571D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0xBF3072E0CFFAE89E` — Native ID `0xBF3072E0CFFAE89E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF3072E0CFFAE89E`
/// - C++ signature: `BOOL _0xBF3072E0CFFAE89E(int p0)`
#[doc(alias = "_0xBF3072E0CFFAE89E")]
#[doc(alias = "N_0xBF3072E0CFFAE89E")]
#[inline]
pub fn _0xbf3072e0cffae89e(p0: i32) -> bool {
    invoke(0xBF3072E0CFFAE89E, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xBFAB5EA7388E1A98` — Native ID `0xBFAB5EA7388E1A98` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBFAB5EA7388E1A98`
/// - C++ signature: `BOOL _0xBFAB5EA7388E1A98()`
#[doc(alias = "_0xBFAB5EA7388E1A98")]
#[doc(alias = "N_0xBFAB5EA7388E1A98")]
#[inline]
pub fn _0xbfab5ea7388e1a98() -> bool {
    invoke(0xBFAB5EA7388E1A98, |_| {})
}

/// `PLAYER::_0xBFECBD7BB26944AA` — Native ID `0xBFECBD7BB26944AA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBFECBD7BB26944AA`
/// - C++ signature: `void _0xBFECBD7BB26944AA(int p0, float p1)`
#[doc(alias = "_0xBFECBD7BB26944AA")]
#[doc(alias = "N_0xBFECBD7BB26944AA")]
#[inline]
pub fn _0xbfecbd7bb26944aa(p0: i32, p1: f32) {
    invoke(0xBFECBD7BB26944AA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xC049EED3DA515380` — Native ID `0xC049EED3DA515380` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC049EED3DA515380`
/// - C++ signature: `void _0xC049EED3DA515380(int p0, BOOL p1)`
#[doc(alias = "_0xC049EED3DA515380")]
#[doc(alias = "N_0xC049EED3DA515380")]
#[inline]
pub fn _0xc049eed3da515380(p0: i32, p1: bool) {
    invoke(0xC049EED3DA515380, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xC0A47B91D6754971` — Native ID `0xC0A47B91D6754971` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC0A47B91D6754971`
/// - C++ signature: `void _0xC0A47B91D6754971(int p0)`
#[doc(alias = "_0xC0A47B91D6754971")]
#[doc(alias = "N_0xC0A47B91D6754971")]
#[inline]
pub fn _0xc0a47b91d6754971(p0: i32) {
    invoke(0xC0A47B91D6754971, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xC0AA44A215CB8933` — Native ID `0xC0AA44A215CB8933` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC0AA44A215CB8933`
/// - C++ signature: `void _0xC0AA44A215CB8933(int p0, Any p1)`
#[doc(alias = "_0xC0AA44A215CB8933")]
#[doc(alias = "N_0xC0AA44A215CB8933")]
#[inline]
pub fn _0xc0aa44a215cb8933(p0: i32, p1: Any) {
    invoke(0xC0AA44A215CB8933, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xC0BACCE30B51C3D2` — Native ID `0xC0BACCE30B51C3D2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC0BACCE30B51C3D2`
/// - C++ signature: `void _0xC0BACCE30B51C3D2(int p0, Vector3 p1)`
#[doc(alias = "_0xC0BACCE30B51C3D2")]
#[doc(alias = "N_0xC0BACCE30B51C3D2")]
#[inline]
pub fn _0xc0bacce30b51c3d2(p0: i32, p1: Vector3) {
    invoke(0xC0BACCE30B51C3D2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xC1633965659D7DBA` — Native ID `0xC1633965659D7DBA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC1633965659D7DBA`
/// - C++ signature: `void _0xC1633965659D7DBA(Entity p0, BOOL p1)`
#[doc(alias = "_0xC1633965659D7DBA")]
#[doc(alias = "N_0xC1633965659D7DBA")]
#[inline]
pub fn _0xc1633965659d7dba(p0: Entity, p1: bool) {
    invoke(0xC1633965659D7DBA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xC1C129DDC33173A2` — Native ID `0xC1C129DDC33173A2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC1C129DDC33173A2`
/// - C++ signature: `Hash _0xC1C129DDC33173A2(int p0)`
#[doc(alias = "_0xC1C129DDC33173A2")]
#[doc(alias = "N_0xC1C129DDC33173A2")]
#[inline]
pub fn _0xc1c129ddc33173a2(p0: i32) -> Hash {
    invoke(0xC1C129DDC33173A2, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xC38B72A5450365B5` — Native ID `0xC38B72A5450365B5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC38B72A5450365B5`
/// - C++ signature: `void _0xC38B72A5450365B5(int p0, int p1)`
#[doc(alias = "_0xC38B72A5450365B5")]
#[doc(alias = "N_0xC38B72A5450365B5")]
#[inline]
pub fn _0xc38b72a5450365b5(p0: i32, p1: i32) {
    invoke(0xC38B72A5450365B5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xC450180DA3DD9F1F` — Native ID `0xC450180DA3DD9F1F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC450180DA3DD9F1F`
/// - C++ signature: `void _0xC450180DA3DD9F1F()`
#[doc(alias = "_0xC450180DA3DD9F1F")]
#[doc(alias = "N_0xC450180DA3DD9F1F")]
#[inline]
pub fn _0xc450180da3dd9f1f() {
    invoke(0xC450180DA3DD9F1F, |_| {})
}

/// `PLAYER::_0xC4ED6B529523720E` — Native ID `0xC4ED6B529523720E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC4ED6B529523720E`
/// - C++ signature: `void _0xC4ED6B529523720E(int p0, int p1, int p2)`
#[doc(alias = "_0xC4ED6B529523720E")]
#[doc(alias = "N_0xC4ED6B529523720E")]
#[inline]
pub fn _0xc4ed6b529523720e(p0: i32, p1: i32, p2: i32) {
    invoke(0xC4ED6B529523720E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xC564DBE7301F124C` — Native ID `0xC564DBE7301F124C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC564DBE7301F124C`
/// - C++ signature: `BOOL _0xC564DBE7301F124C(int p0, int p1, Any p2)`
#[doc(alias = "_0xC564DBE7301F124C")]
#[doc(alias = "N_0xC564DBE7301F124C")]
#[inline]
pub fn _0xc564dbe7301f124c(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xC564DBE7301F124C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xC62EB7180D2D9B96` — Native ID `0xC62EB7180D2D9B96` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC62EB7180D2D9B96`
/// - C++ signature: `void _0xC62EB7180D2D9B96(int p0, BOOL p1)`
#[doc(alias = "_0xC62EB7180D2D9B96")]
#[doc(alias = "N_0xC62EB7180D2D9B96")]
#[inline]
pub fn _0xc62eb7180d2d9b96(p0: i32, p1: bool) {
    invoke(0xC62EB7180D2D9B96, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xC6396759E4A85D45` — Native ID `0xC6396759E4A85D45` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC6396759E4A85D45`
/// - C++ signature: `BOOL _0xC6396759E4A85D45(int p0, int p1, Any p2)`
#[doc(alias = "_0xC6396759E4A85D45")]
#[doc(alias = "N_0xC6396759E4A85D45")]
#[inline]
pub fn _0xc6396759e4a85d45(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xC6396759E4A85D45, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xC6BE24CDE9C138D4` — Native ID `0xC6BE24CDE9C138D4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC6BE24CDE9C138D4`
/// - C++ signature: `void _0xC6BE24CDE9C138D4(int p0)`
#[doc(alias = "_0xC6BE24CDE9C138D4")]
#[doc(alias = "N_0xC6BE24CDE9C138D4")]
#[inline]
pub fn _0xc6be24cde9c138d4(p0: i32) {
    invoke(0xC6BE24CDE9C138D4, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xC728BBA9810D5D01` — Native ID `0xC728BBA9810D5D01` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC728BBA9810D5D01`
/// - C++ signature: `void _0xC728BBA9810D5D01(int p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xC728BBA9810D5D01")]
#[doc(alias = "N_0xC728BBA9810D5D01")]
#[inline]
pub fn _0xc728bba9810d5d01(p0: i32, p1: i32, p2: bool, p3: bool) {
    invoke(0xC728BBA9810D5D01, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0xC7AE675388554FF1` — Native ID `0xC7AE675388554FF1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC7AE675388554FF1`
/// - C++ signature: `BOOL _0xC7AE675388554FF1(Entity p0, int p1)`
#[doc(alias = "_0xC7AE675388554FF1")]
#[doc(alias = "N_0xC7AE675388554FF1")]
#[inline]
pub fn _0xc7ae675388554ff1(p0: Entity, p1: i32) -> bool {
    invoke(0xC7AE675388554FF1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xC8CDC967C4EE1412` — Native ID `0xC8CDC967C4EE1412` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC8CDC967C4EE1412`
/// - C++ signature: `void _0xC8CDC967C4EE1412(Vector3 p0, BOOL p1, float p2, int p3)`
#[doc(alias = "_0xC8CDC967C4EE1412")]
#[doc(alias = "N_0xC8CDC967C4EE1412")]
#[inline]
pub fn _0xc8cdc967c4ee1412(p0: Vector3, p1: bool, p2: f32, p3: i32) {
    invoke(0xC8CDC967C4EE1412, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0xC8DE3428BE5FEAE4` — Native ID `0xC8DE3428BE5FEAE4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC8DE3428BE5FEAE4`
/// - C++ signature: `int _0xC8DE3428BE5FEAE4()`
#[doc(alias = "_0xC8DE3428BE5FEAE4")]
#[doc(alias = "N_0xC8DE3428BE5FEAE4")]
#[inline]
pub fn _0xc8de3428be5feae4() -> i32 {
    invoke(0xC8DE3428BE5FEAE4, |_| {})
}

/// `PLAYER::_0xCAD84A37FF790367` — Native ID `0xCAD84A37FF790367` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCAD84A37FF790367`
/// - C++ signature: `void _0xCAD84A37FF790367(Any p0, Any p1)`
#[doc(alias = "_0xCAD84A37FF790367")]
#[doc(alias = "N_0xCAD84A37FF790367")]
#[inline]
pub fn _0xcad84a37ff790367(p0: Any, p1: Any) {
    invoke(0xCAD84A37FF790367, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xCBF2E7041A83E514` — Native ID `0xCBF2E7041A83E514` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCBF2E7041A83E514`
/// - C++ signature: `void _0xCBF2E7041A83E514(int p0)`
#[doc(alias = "_0xCBF2E7041A83E514")]
#[doc(alias = "N_0xCBF2E7041A83E514")]
#[inline]
pub fn _0xcbf2e7041a83e514(p0: i32) {
    invoke(0xCBF2E7041A83E514, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xCC94A82A03884C23` — Native ID `0xCC94A82A03884C23` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCC94A82A03884C23`
/// - C++ signature: `void _0xCC94A82A03884C23(Entity p0, BOOL p1)`
#[doc(alias = "_0xCC94A82A03884C23")]
#[doc(alias = "N_0xCC94A82A03884C23")]
#[inline]
pub fn _0xcc94a82a03884c23(p0: Entity, p1: bool) {
    invoke(0xCC94A82A03884C23, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xCD925ECB4523357F` — Native ID `0xCD925ECB4523357F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCD925ECB4523357F`
/// - C++ signature: `BOOL _0xCD925ECB4523357F(int p0, Any p1)`
#[doc(alias = "_0xCD925ECB4523357F")]
#[doc(alias = "N_0xCD925ECB4523357F")]
#[inline]
pub fn _0xcd925ecb4523357f(p0: i32, p1: Any) -> bool {
    invoke(0xCD925ECB4523357F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xCE0179A02562841D` — Native ID `0xCE0179A02562841D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCE0179A02562841D`
/// - C++ signature: `int _0xCE0179A02562841D(Any p0, int p1, int p2)`
#[doc(alias = "_0xCE0179A02562841D")]
#[doc(alias = "N_0xCE0179A02562841D")]
#[inline]
pub fn _0xce0179a02562841d(p0: Any, p1: i32, p2: i32) -> i32 {
    invoke(0xCE0179A02562841D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xCE0D593AE3BF0383` — Native ID `0xCE0D593AE3BF0383` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCE0D593AE3BF0383`
/// - C++ signature: `void _0xCE0D593AE3BF0383(Any p0)`
#[doc(alias = "_0xCE0D593AE3BF0383")]
#[doc(alias = "N_0xCE0D593AE3BF0383")]
#[inline]
pub fn _0xce0d593ae3bf0383(p0: Any) {
    invoke(0xCE0D593AE3BF0383, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xCEB595D07A05F84F` — Native ID `0xCEB595D07A05F84F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCEB595D07A05F84F`
/// - C++ signature: `void _0xCEB595D07A05F84F()`
#[doc(alias = "_0xCEB595D07A05F84F")]
#[doc(alias = "N_0xCEB595D07A05F84F")]
#[inline]
pub fn _0xceb595d07a05f84f() {
    invoke(0xCEB595D07A05F84F, |_| {})
}

/// `PLAYER::_0xCEB79E5C9BB2370A` — Native ID `0xCEB79E5C9BB2370A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCEB79E5C9BB2370A`
/// - C++ signature: `BOOL _0xCEB79E5C9BB2370A(int p0)`
#[doc(alias = "_0xCEB79E5C9BB2370A")]
#[doc(alias = "N_0xCEB79E5C9BB2370A")]
#[inline]
pub fn _0xceb79e5c9bb2370a(p0: i32) -> bool {
    invoke(0xCEB79E5C9BB2370A, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xCFA33217B89C90E4` — Native ID `0xCFA33217B89C90E4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCFA33217B89C90E4`
/// - C++ signature: `void _0xCFA33217B89C90E4(int p0, Hash p1)`
#[doc(alias = "_0xCFA33217B89C90E4")]
#[doc(alias = "N_0xCFA33217B89C90E4")]
#[inline]
pub fn _0xcfa33217b89c90e4(p0: i32, p1: Hash) {
    invoke(0xCFA33217B89C90E4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xD00BBC05BA38C563` — Native ID `0xD00BBC05BA38C563` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD00BBC05BA38C563`
/// - C++ signature: `void _0xD00BBC05BA38C563(int p0)`
#[doc(alias = "_0xD00BBC05BA38C563")]
#[doc(alias = "N_0xD00BBC05BA38C563")]
#[inline]
pub fn _0xd00bbc05ba38c563(p0: i32) {
    invoke(0xD00BBC05BA38C563, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xD05CADA973CF184D` — Native ID `0xD05CADA973CF184D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD05CADA973CF184D`
/// - C++ signature: `void _0xD05CADA973CF184D(int p0, Hash p1)`
#[doc(alias = "_0xD05CADA973CF184D")]
#[doc(alias = "N_0xD05CADA973CF184D")]
#[inline]
pub fn _0xd05cada973cf184d(p0: i32, p1: Hash) {
    invoke(0xD05CADA973CF184D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xD17899AA468EB30F` — Native ID `0xD17899AA468EB30F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD17899AA468EB30F`
/// - C++ signature: `Entity _0xD17899AA468EB30F()`
#[doc(alias = "_0xD17899AA468EB30F")]
#[doc(alias = "N_0xD17899AA468EB30F")]
#[inline]
pub fn _0xd17899aa468eb30f() -> Entity {
    invoke(0xD17899AA468EB30F, |_| {})
}

/// `PLAYER::_0xD19125F05C349A7D` — Native ID `0xD19125F05C349A7D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD19125F05C349A7D`
/// - C++ signature: `void _0xD19125F05C349A7D(int p0)`
#[doc(alias = "_0xD19125F05C349A7D")]
#[doc(alias = "N_0xD19125F05C349A7D")]
#[inline]
pub fn _0xd19125f05c349a7d(p0: i32) {
    invoke(0xD19125F05C349A7D, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xD27A4E61E75152D3` — Native ID `0xD27A4E61E75152D3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD27A4E61E75152D3`
/// - C++ signature: `void _0xD27A4E61E75152D3(int p0, Any p1)`
#[doc(alias = "_0xD27A4E61E75152D3")]
#[doc(alias = "N_0xD27A4E61E75152D3")]
#[inline]
pub fn _0xd27a4e61e75152d3(p0: i32, p1: Any) {
    invoke(0xD27A4E61E75152D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xD3A9B7AF2AB611C6` — Native ID `0xD3A9B7AF2AB611C6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD3A9B7AF2AB611C6`
/// - C++ signature: `void _0xD3A9B7AF2AB611C6(int p0)`
#[doc(alias = "_0xD3A9B7AF2AB611C6")]
#[doc(alias = "N_0xD3A9B7AF2AB611C6")]
#[inline]
pub fn _0xd3a9b7af2ab611c6(p0: i32) {
    invoke(0xD3A9B7AF2AB611C6, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xD3CF049D2B06083D` — Native ID `0xD3CF049D2B06083D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD3CF049D2B06083D`
/// - C++ signature: `int _0xD3CF049D2B06083D(Any p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, Any p13, Any p14, Any p15, Any p16, Any p17)`
#[doc(alias = "_0xD3CF049D2B06083D")]
#[doc(alias = "N_0xD3CF049D2B06083D")]
#[inline]
pub fn _0xd3cf049d2b06083d(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: Any, p14: Any, p15: Any, p16: Any, p17: Any) -> i32 {
    invoke(0xD3CF049D2B06083D, |args| {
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
        push_arg(args, &p12);
        push_arg(args, &p13);
        push_arg(args, &p14);
        push_arg(args, &p15);
        push_arg(args, &p16);
        push_arg(args, &p17);
    })
}

/// `PLAYER::_0xD4A05A2A942363DA` — Native ID `0xD4A05A2A942363DA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD4A05A2A942363DA`
/// - C++ signature: `BOOL _0xD4A05A2A942363DA(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0xD4A05A2A942363DA")]
#[doc(alias = "N_0xD4A05A2A942363DA")]
#[inline]
pub fn _0xd4a05a2a942363da(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0xD4A05A2A942363DA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0xD4CB61185D342A33` — Native ID `0xD4CB61185D342A33` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD4CB61185D342A33`
/// - C++ signature: `BOOL _0xD4CB61185D342A33(int p0, int p1)`
#[doc(alias = "_0xD4CB61185D342A33")]
#[doc(alias = "N_0xD4CB61185D342A33")]
#[inline]
pub fn _0xd4cb61185d342a33(p0: i32, p1: i32) -> bool {
    invoke(0xD4CB61185D342A33, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xD4F9C2B334B25C21` — Native ID `0xD4F9C2B334B25C21` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD4F9C2B334B25C21`
/// - C++ signature: `void _0xD4F9C2B334B25C21(int p0, int p1)`
#[doc(alias = "_0xD4F9C2B334B25C21")]
#[doc(alias = "N_0xD4F9C2B334B25C21")]
#[inline]
pub fn _0xd4f9c2b334b25c21(p0: i32, p1: i32) {
    invoke(0xD4F9C2B334B25C21, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xD54B365970D5FA20` — Native ID `0xD54B365970D5FA20` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD54B365970D5FA20`
/// - C++ signature: `void _0xD54B365970D5FA20(int p0)`
#[doc(alias = "_0xD54B365970D5FA20")]
#[doc(alias = "N_0xD54B365970D5FA20")]
#[inline]
pub fn _0xd54b365970d5fa20(p0: i32) {
    invoke(0xD54B365970D5FA20, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xD552A25ECFC8B5DD` — Native ID `0xD552A25ECFC8B5DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD552A25ECFC8B5DD`
/// - C++ signature: `void _0xD552A25ECFC8B5DD(Entity p0, int p1)`
#[doc(alias = "_0xD552A25ECFC8B5DD")]
#[doc(alias = "N_0xD552A25ECFC8B5DD")]
#[inline]
pub fn _0xd552a25ecfc8b5dd(p0: Entity, p1: i32) {
    invoke(0xD552A25ECFC8B5DD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xD5763288B2950DA6` — Native ID `0xD5763288B2950DA6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD5763288B2950DA6`
/// - C++ signature: `void _0xD5763288B2950DA6(int p0)`
#[doc(alias = "_0xD5763288B2950DA6")]
#[doc(alias = "N_0xD5763288B2950DA6")]
#[inline]
pub fn _0xd5763288b2950da6(p0: i32) {
    invoke(0xD5763288B2950DA6, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xD5BE0FA996E3E704` — Native ID `0xD5BE0FA996E3E704` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD5BE0FA996E3E704`
/// - C++ signature: `void _0xD5BE0FA996E3E704(int p0, int p1, float p2, float p3, int p4, float p5)`
#[doc(alias = "_0xD5BE0FA996E3E704")]
#[doc(alias = "N_0xD5BE0FA996E3E704")]
#[inline]
pub fn _0xd5be0fa996e3e704(p0: i32, p1: i32, p2: f32, p3: f32, p4: i32, p5: f32) {
    invoke(0xD5BE0FA996E3E704, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PLAYER::_0xD83F573FD2C90F1C` — Native ID `0xD83F573FD2C90F1C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD83F573FD2C90F1C`
/// - C++ signature: `void _0xD83F573FD2C90F1C(Entity p0, int p1, float p2)`
#[doc(alias = "_0xD83F573FD2C90F1C")]
#[doc(alias = "N_0xD83F573FD2C90F1C")]
#[inline]
pub fn _0xd83f573fd2c90f1c(p0: Entity, p1: i32, p2: f32) {
    invoke(0xD83F573FD2C90F1C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xD887F29B1E4B71CB` — Native ID `0xD887F29B1E4B71CB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD887F29B1E4B71CB`
/// - C++ signature: `void _0xD887F29B1E4B71CB()`
#[doc(alias = "_0xD887F29B1E4B71CB")]
#[doc(alias = "N_0xD887F29B1E4B71CB")]
#[inline]
pub fn _0xd887f29b1e4b71cb() {
    invoke(0xD887F29B1E4B71CB, |_| {})
}

/// `PLAYER::_0xD8D8F1CE7E5BC02B` — Native ID `0xD8D8F1CE7E5BC02B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD8D8F1CE7E5BC02B`
/// - C++ signature: `void _0xD8D8F1CE7E5BC02B(Entity p0)`
#[doc(alias = "_0xD8D8F1CE7E5BC02B")]
#[doc(alias = "N_0xD8D8F1CE7E5BC02B")]
#[inline]
pub fn _0xd8d8f1ce7e5bc02b(p0: Entity) {
    invoke(0xD8D8F1CE7E5BC02B, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xD91F18C8268DCF73` — Native ID `0xD91F18C8268DCF73` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD91F18C8268DCF73`
/// - C++ signature: `BOOL _0xD91F18C8268DCF73()`
#[doc(alias = "_0xD91F18C8268DCF73")]
#[doc(alias = "N_0xD91F18C8268DCF73")]
#[inline]
pub fn _0xd91f18c8268dcf73() -> bool {
    invoke(0xD91F18C8268DCF73, |_| {})
}

/// `PLAYER::_0xD9EE36D7A7D55161` — Native ID `0xD9EE36D7A7D55161` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD9EE36D7A7D55161`
/// - C++ signature: `void _0xD9EE36D7A7D55161(int p0, int p1, int p2)`
#[doc(alias = "_0xD9EE36D7A7D55161")]
#[doc(alias = "N_0xD9EE36D7A7D55161")]
#[inline]
pub fn _0xd9ee36d7a7d55161(p0: i32, p1: i32, p2: i32) {
    invoke(0xD9EE36D7A7D55161, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xDA932CAEE92F54FB` — Native ID `0xDA932CAEE92F54FB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDA932CAEE92F54FB`
/// - C++ signature: `void _0xDA932CAEE92F54FB(int p0, Any p1)`
#[doc(alias = "_0xDA932CAEE92F54FB")]
#[doc(alias = "N_0xDA932CAEE92F54FB")]
#[inline]
pub fn _0xda932caee92f54fb(p0: i32, p1: Any) {
    invoke(0xDA932CAEE92F54FB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xDAAF288E4A0E2383` — Native ID `0xDAAF288E4A0E2383` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDAAF288E4A0E2383`
/// - C++ signature: `void _0xDAAF288E4A0E2383(int p0)`
#[doc(alias = "_0xDAAF288E4A0E2383")]
#[doc(alias = "N_0xDAAF288E4A0E2383")]
#[inline]
pub fn _0xdaaf288e4a0e2383(p0: i32) {
    invoke(0xDAAF288E4A0E2383, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xDAE6089FC1D93D22` — Native ID `0xDAE6089FC1D93D22` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDAE6089FC1D93D22`
/// - C++ signature: `Hash _0xDAE6089FC1D93D22(int p0)`
#[doc(alias = "_0xDAE6089FC1D93D22")]
#[doc(alias = "N_0xDAE6089FC1D93D22")]
#[inline]
pub fn _0xdae6089fc1d93d22(p0: i32) -> Hash {
    invoke(0xDAE6089FC1D93D22, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xDB92BB9C153F1B6B` — Native ID `0xDB92BB9C153F1B6B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDB92BB9C153F1B6B`
/// - C++ signature: `void _0xDB92BB9C153F1B6B(Entity p0, BOOL p1)`
#[doc(alias = "_0xDB92BB9C153F1B6B")]
#[doc(alias = "N_0xDB92BB9C153F1B6B")]
#[inline]
pub fn _0xdb92bb9c153f1b6b(p0: Entity, p1: bool) {
    invoke(0xDB92BB9C153F1B6B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xDBAEABF8D0727603` — Native ID `0xDBAEABF8D0727603` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDBAEABF8D0727603`
/// - C++ signature: `void _0xDBAEABF8D0727603(BOOL p0)`
#[doc(alias = "_0xDBAEABF8D0727603")]
#[doc(alias = "N_0xDBAEABF8D0727603")]
#[inline]
pub fn _0xdbaeabf8d0727603(p0: bool) {
    invoke(0xDBAEABF8D0727603, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xDBC5FD94E329B1B7` — Native ID `0xDBC5FD94E329B1B7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDBC5FD94E329B1B7`
/// - C++ signature: `float _0xDBC5FD94E329B1B7(int p0)`
#[doc(alias = "_0xDBC5FD94E329B1B7")]
#[doc(alias = "N_0xDBC5FD94E329B1B7")]
#[inline]
pub fn _0xdbc5fd94e329b1b7(p0: i32) -> f32 {
    invoke(0xDBC5FD94E329B1B7, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xDCB62106D19F9F6E` — Native ID `0xDCB62106D19F9F6E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDCB62106D19F9F6E`
/// - C++ signature: `void _0xDCB62106D19F9F6E(int p0, float p1)`
#[doc(alias = "_0xDCB62106D19F9F6E")]
#[doc(alias = "N_0xDCB62106D19F9F6E")]
#[inline]
pub fn _0xdcb62106d19f9f6e(p0: i32, p1: f32) {
    invoke(0xDCB62106D19F9F6E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xDE0658B8A0336CC0` — Native ID `0xDE0658B8A0336CC0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDE0658B8A0336CC0`
/// - C++ signature: `void _0xDE0658B8A0336CC0(int p0, Any p1)`
#[doc(alias = "_0xDE0658B8A0336CC0")]
#[doc(alias = "N_0xDE0658B8A0336CC0")]
#[inline]
pub fn _0xde0658b8a0336cc0(p0: i32, p1: Any) {
    invoke(0xDE0658B8A0336CC0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xDE8BEF85898FC871` — Native ID `0xDE8BEF85898FC871` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDE8BEF85898FC871`
/// - C++ signature: `void _0xDE8BEF85898FC871(BOOL p0, BOOL p1)`
#[doc(alias = "_0xDE8BEF85898FC871")]
#[doc(alias = "N_0xDE8BEF85898FC871")]
#[inline]
pub fn _0xde8bef85898fc871(p0: bool, p1: bool) {
    invoke(0xDE8BEF85898FC871, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xDEDAFF13C9A5FF1F` — Native ID `0xDEDAFF13C9A5FF1F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDEDAFF13C9A5FF1F`
/// - C++ signature: `BOOL _0xDEDAFF13C9A5FF1F(int p0, Any p1)`
#[doc(alias = "_0xDEDAFF13C9A5FF1F")]
#[doc(alias = "N_0xDEDAFF13C9A5FF1F")]
#[inline]
pub fn _0xdedaff13c9a5ff1f(p0: i32, p1: Any) -> bool {
    invoke(0xDEDAFF13C9A5FF1F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xDF53BC95D788C9F5` — Native ID `0xDF53BC95D788C9F5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDF53BC95D788C9F5`
/// - C++ signature: `void _0xDF53BC95D788C9F5(Hash p0)`
#[doc(alias = "_0xDF53BC95D788C9F5")]
#[doc(alias = "N_0xDF53BC95D788C9F5")]
#[inline]
pub fn _0xdf53bc95d788c9f5(p0: Hash) {
    invoke(0xDF53BC95D788C9F5, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xE039897F40DCC014` — Native ID `0xE039897F40DCC014` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE039897F40DCC014`
/// - C++ signature: `BOOL _0xE039897F40DCC014(int p0, int p1, Any p2)`
#[doc(alias = "_0xE039897F40DCC014")]
#[doc(alias = "N_0xE039897F40DCC014")]
#[inline]
pub fn _0xe039897f40dcc014(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xE039897F40DCC014, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xE0550C30FFE276C6` — Native ID `0xE0550C30FFE276C6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE0550C30FFE276C6`
/// - C++ signature: `void _0xE0550C30FFE276C6(int p0, int p1, BOOL p2)`
#[doc(alias = "_0xE0550C30FFE276C6")]
#[doc(alias = "N_0xE0550C30FFE276C6")]
#[inline]
pub fn _0xe0550c30ffe276c6(p0: i32, p1: i32, p2: bool) {
    invoke(0xE0550C30FFE276C6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xE05F82BA56E21D23` — Native ID `0xE05F82BA56E21D23` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE05F82BA56E21D23`
/// - C++ signature: `BOOL _0xE05F82BA56E21D23(Vector3 p0, BOOL p1)`
#[doc(alias = "_0xE05F82BA56E21D23")]
#[doc(alias = "N_0xE05F82BA56E21D23")]
#[inline]
pub fn _0xe05f82ba56e21d23(p0: Vector3, p1: bool) -> bool {
    invoke(0xE05F82BA56E21D23, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xE0D1FF3D2AB4AA5C` — Native ID `0xE0D1FF3D2AB4AA5C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE0D1FF3D2AB4AA5C`
/// - C++ signature: `void _0xE0D1FF3D2AB4AA5C(Entity p0, int p1, float p2)`
#[doc(alias = "_0xE0D1FF3D2AB4AA5C")]
#[doc(alias = "N_0xE0D1FF3D2AB4AA5C")]
#[inline]
pub fn _0xe0d1ff3d2ab4aa5c(p0: Entity, p1: i32, p2: f32) {
    invoke(0xE0D1FF3D2AB4AA5C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xE269CCAD7058F5EE` — Native ID `0xE269CCAD7058F5EE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE269CCAD7058F5EE`
/// - C++ signature: `void _0xE269CCAD7058F5EE(int p0)`
#[doc(alias = "_0xE269CCAD7058F5EE")]
#[doc(alias = "N_0xE269CCAD7058F5EE")]
#[inline]
pub fn _0xe269ccad7058f5ee(p0: i32) {
    invoke(0xE269CCAD7058F5EE, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xE41ABC868C0EEA17` — Native ID `0xE41ABC868C0EEA17` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE41ABC868C0EEA17`
/// - C++ signature: `void _0xE41ABC868C0EEA17(Any p0)`
#[doc(alias = "_0xE41ABC868C0EEA17")]
#[doc(alias = "N_0xE41ABC868C0EEA17")]
#[inline]
pub fn _0xe41abc868c0eea17(p0: Any) {
    invoke(0xE41ABC868C0EEA17, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xE511D254B392363D` — Native ID `0xE511D254B392363D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE511D254B392363D`
/// - C++ signature: `void _0xE511D254B392363D(int p0, int p1)`
#[doc(alias = "_0xE511D254B392363D")]
#[doc(alias = "N_0xE511D254B392363D")]
#[inline]
pub fn _0xe511d254b392363d(p0: i32, p1: i32) {
    invoke(0xE511D254B392363D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xE51744387071BD00` — Native ID `0xE51744387071BD00` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE51744387071BD00`
/// - C++ signature: `void _0xE51744387071BD00(BOOL p0)`
#[doc(alias = "_0xE51744387071BD00")]
#[doc(alias = "N_0xE51744387071BD00")]
#[inline]
pub fn _0xe51744387071bd00(p0: bool) {
    invoke(0xE51744387071BD00, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xE5D63792B56C6889` — Native ID `0xE5D63792B56C6889` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE5D63792B56C6889`
/// - C++ signature: `void _0xE5D63792B56C6889(int p0)`
#[doc(alias = "_0xE5D63792B56C6889")]
#[doc(alias = "N_0xE5D63792B56C6889")]
#[inline]
pub fn _0xe5d63792b56c6889(p0: i32) {
    invoke(0xE5D63792B56C6889, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xE62D59D72E80E65E` — Native ID `0xE62D59D72E80E65E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE62D59D72E80E65E`
/// - C++ signature: `void _0xE62D59D72E80E65E(Entity p0, int p1)`
#[doc(alias = "_0xE62D59D72E80E65E")]
#[doc(alias = "N_0xE62D59D72E80E65E")]
#[inline]
pub fn _0xe62d59d72e80e65e(p0: Entity, p1: i32) {
    invoke(0xE62D59D72E80E65E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xE63049942B4F0B55` — Native ID `0xE63049942B4F0B55` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE63049942B4F0B55`
/// - C++ signature: `void _0xE63049942B4F0B55(int p0, BOOL p1)`
#[doc(alias = "_0xE63049942B4F0B55")]
#[doc(alias = "N_0xE63049942B4F0B55")]
#[inline]
pub fn _0xe63049942b4f0b55(p0: i32, p1: bool) {
    invoke(0xE63049942B4F0B55, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xE682DACD61620579` — Native ID `0xE682DACD61620579` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE682DACD61620579`
/// - C++ signature: `void _0xE682DACD61620579()`
#[doc(alias = "_0xE682DACD61620579")]
#[doc(alias = "N_0xE682DACD61620579")]
#[inline]
pub fn _0xe682dacd61620579() {
    invoke(0xE682DACD61620579, |_| {})
}

/// `PLAYER::_0xE6A54FA37EBEEFF1` — Native ID `0xE6A54FA37EBEEFF1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE6A54FA37EBEEFF1`
/// - C++ signature: `int _0xE6A54FA37EBEEFF1(int p0, BOOL p1)`
#[doc(alias = "_0xE6A54FA37EBEEFF1")]
#[doc(alias = "N_0xE6A54FA37EBEEFF1")]
#[inline]
pub fn _0xe6a54fa37ebeeff1(p0: i32, p1: bool) -> i32 {
    invoke(0xE6A54FA37EBEEFF1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xE7AB508CEB716DB9` — Native ID `0xE7AB508CEB716DB9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE7AB508CEB716DB9`
/// - C++ signature: `void _0xE7AB508CEB716DB9(int p0, int p1)`
#[doc(alias = "_0xE7AB508CEB716DB9")]
#[doc(alias = "N_0xE7AB508CEB716DB9")]
#[inline]
pub fn _0xe7ab508ceb716db9(p0: i32, p1: i32) {
    invoke(0xE7AB508CEB716DB9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xE7F3E8D743D569FC` — Native ID `0xE7F3E8D743D569FC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE7F3E8D743D569FC`
/// - C++ signature: `void _0xE7F3E8D743D569FC(Any p0, int p1)`
#[doc(alias = "_0xE7F3E8D743D569FC")]
#[doc(alias = "N_0xE7F3E8D743D569FC")]
#[inline]
pub fn _0xe7f3e8d743d569fc(p0: Any, p1: i32) {
    invoke(0xE7F3E8D743D569FC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xE8BB5A4A12A329E1` — Native ID `0xE8BB5A4A12A329E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE8BB5A4A12A329E1`
/// - C++ signature: `void _0xE8BB5A4A12A329E1(int p0)`
#[doc(alias = "_0xE8BB5A4A12A329E1")]
#[doc(alias = "N_0xE8BB5A4A12A329E1")]
#[inline]
pub fn _0xe8bb5a4a12a329e1(p0: i32) {
    invoke(0xE8BB5A4A12A329E1, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xE8EB16D7A1645CA2` — Native ID `0xE8EB16D7A1645CA2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE8EB16D7A1645CA2`
/// - C++ signature: `BOOL _0xE8EB16D7A1645CA2()`
#[doc(alias = "_0xE8EB16D7A1645CA2")]
#[doc(alias = "N_0xE8EB16D7A1645CA2")]
#[inline]
pub fn _0xe8eb16d7a1645ca2() -> bool {
    invoke(0xE8EB16D7A1645CA2, |_| {})
}

/// `PLAYER::_0xE998671F8936516F` — Native ID `0xE998671F8936516F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE998671F8936516F`
/// - C++ signature: `void _0xE998671F8936516F(int p0, BOOL p1)`
#[doc(alias = "_0xE998671F8936516F")]
#[doc(alias = "N_0xE998671F8936516F")]
#[inline]
pub fn _0xe998671f8936516f(p0: i32, p1: bool) {
    invoke(0xE998671F8936516F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xEA6D2F94BF0EA4A4` — Native ID `0xEA6D2F94BF0EA4A4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA6D2F94BF0EA4A4`
/// - C++ signature: `int _0xEA6D2F94BF0EA4A4(int p0)`
#[doc(alias = "_0xEA6D2F94BF0EA4A4")]
#[doc(alias = "N_0xEA6D2F94BF0EA4A4")]
#[inline]
pub fn _0xea6d2f94bf0ea4a4(p0: i32) -> i32 {
    invoke(0xEA6D2F94BF0EA4A4, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xEA6D46237CA963C7` — Native ID `0xEA6D46237CA963C7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA6D46237CA963C7`
/// - C++ signature: `BOOL _0xEA6D46237CA963C7(Entity p0, int p1)`
#[doc(alias = "_0xEA6D46237CA963C7")]
#[doc(alias = "N_0xEA6D46237CA963C7")]
#[inline]
pub fn _0xea6d46237ca963c7(p0: Entity, p1: i32) -> bool {
    invoke(0xEA6D46237CA963C7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xEB7F0F5F5731E5B8` — Native ID `0xEB7F0F5F5731E5B8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEB7F0F5F5731E5B8`
/// - C++ signature: `void _0xEB7F0F5F5731E5B8()`
#[doc(alias = "_0xEB7F0F5F5731E5B8")]
#[doc(alias = "N_0xEB7F0F5F5731E5B8")]
#[inline]
pub fn _0xeb7f0f5f5731e5b8() {
    invoke(0xEB7F0F5F5731E5B8, |_| {})
}

/// `PLAYER::_0xEDA1A08A5A88D791` — Native ID `0xEDA1A08A5A88D791` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEDA1A08A5A88D791`
/// - C++ signature: `BOOL _0xEDA1A08A5A88D791(int p0, int p1, int p2, Any p3)`
#[doc(alias = "_0xEDA1A08A5A88D791")]
#[doc(alias = "N_0xEDA1A08A5A88D791")]
#[inline]
pub fn _0xeda1a08a5a88d791(p0: i32, p1: i32, p2: i32, p3: Any) -> bool {
    invoke(0xEDA1A08A5A88D791, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0xEDDAD55304277265` — Native ID `0xEDDAD55304277265` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEDDAD55304277265`
/// - C++ signature: `void _0xEDDAD55304277265(int p0)`
#[doc(alias = "_0xEDDAD55304277265")]
#[doc(alias = "N_0xEDDAD55304277265")]
#[inline]
pub fn _0xeddad55304277265(p0: i32) {
    invoke(0xEDDAD55304277265, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xEE166C178BAE6C3F` — Native ID `0xEE166C178BAE6C3F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE166C178BAE6C3F`
/// - C++ signature: `void _0xEE166C178BAE6C3F(int p0)`
#[doc(alias = "_0xEE166C178BAE6C3F")]
#[doc(alias = "N_0xEE166C178BAE6C3F")]
#[inline]
pub fn _0xee166c178bae6c3f(p0: i32) {
    invoke(0xEE166C178BAE6C3F, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xEE180F2C60D99935` — Native ID `0xEE180F2C60D99935` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE180F2C60D99935`
/// - C++ signature: `void _0xEE180F2C60D99935(int p0)`
#[doc(alias = "_0xEE180F2C60D99935")]
#[doc(alias = "N_0xEE180F2C60D99935")]
#[inline]
pub fn _0xee180f2c60d99935(p0: i32) {
    invoke(0xEE180F2C60D99935, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xEE600F22A0657B1F` — Native ID `0xEE600F22A0657B1F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE600F22A0657B1F`
/// - C++ signature: `void _0xEE600F22A0657B1F(int p0, int p1)`
#[doc(alias = "_0xEE600F22A0657B1F")]
#[doc(alias = "N_0xEE600F22A0657B1F")]
#[inline]
pub fn _0xee600f22a0657b1f(p0: i32, p1: i32) {
    invoke(0xEE600F22A0657B1F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xEE97F74570FB187B` — Native ID `0xEE97F74570FB187B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE97F74570FB187B`
/// - C++ signature: `void _0xEE97F74570FB187B(int p0, int p1)`
#[doc(alias = "_0xEE97F74570FB187B")]
#[doc(alias = "N_0xEE97F74570FB187B")]
#[inline]
pub fn _0xee97f74570fb187b(p0: i32, p1: i32) {
    invoke(0xEE97F74570FB187B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xEEBFB3D7E307FE5E` — Native ID `0xEEBFB3D7E307FE5E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEEBFB3D7E307FE5E`
/// - C++ signature: `void _0xEEBFB3D7E307FE5E()`
#[doc(alias = "_0xEEBFB3D7E307FE5E")]
#[doc(alias = "N_0xEEBFB3D7E307FE5E")]
#[inline]
pub fn _0xeebfb3d7e307fe5e() {
    invoke(0xEEBFB3D7E307FE5E, |_| {})
}

/// `PLAYER::_0xEEDC4C8A4BC07989` — Native ID `0xEEDC4C8A4BC07989` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEEDC4C8A4BC07989`
/// - C++ signature: `void _0xEEDC4C8A4BC07989(int p0, Any p1, int p2)`
#[doc(alias = "_0xEEDC4C8A4BC07989")]
#[doc(alias = "N_0xEEDC4C8A4BC07989")]
#[inline]
pub fn _0xeedc4c8a4bc07989(p0: i32, p1: Any, p2: i32) {
    invoke(0xEEDC4C8A4BC07989, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xEF7E0783BE5A240B` — Native ID `0xEF7E0783BE5A240B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF7E0783BE5A240B`
/// - C++ signature: `float _0xEF7E0783BE5A240B(int p0)`
#[doc(alias = "_0xEF7E0783BE5A240B")]
#[doc(alias = "N_0xEF7E0783BE5A240B")]
#[inline]
pub fn _0xef7e0783be5a240b(p0: i32) -> f32 {
    invoke(0xEF7E0783BE5A240B, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xF01696A418381024` — Native ID `0xF01696A418381024` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF01696A418381024`
/// - C++ signature: `void _0xF01696A418381024(int p0, float p1)`
#[doc(alias = "_0xF01696A418381024")]
#[doc(alias = "N_0xF01696A418381024")]
#[inline]
pub fn _0xf01696a418381024(p0: i32, p1: f32) {
    invoke(0xF01696A418381024, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xF0A78BF97A818BD1` — Native ID `0xF0A78BF97A818BD1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF0A78BF97A818BD1`
/// - C++ signature: `void _0xF0A78BF97A818BD1(int p0, Hash p1)`
#[doc(alias = "_0xF0A78BF97A818BD1")]
#[doc(alias = "N_0xF0A78BF97A818BD1")]
#[inline]
pub fn _0xf0a78bf97a818bd1(p0: i32, p1: Hash) {
    invoke(0xF0A78BF97A818BD1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xF1249BCCAA424A1E` — Native ID `0xF1249BCCAA424A1E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF1249BCCAA424A1E`
/// - C++ signature: `BOOL _0xF1249BCCAA424A1E()`
#[doc(alias = "_0xF1249BCCAA424A1E")]
#[doc(alias = "N_0xF1249BCCAA424A1E")]
#[inline]
pub fn _0xf1249bccaa424a1e() -> bool {
    invoke(0xF1249BCCAA424A1E, |_| {})
}

/// `PLAYER::_0xF2713A2FA9ED06EC` — Native ID `0xF2713A2FA9ED06EC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF2713A2FA9ED06EC`
/// - C++ signature: `Entity _0xF2713A2FA9ED06EC(int p0)`
#[doc(alias = "_0xF2713A2FA9ED06EC")]
#[doc(alias = "N_0xF2713A2FA9ED06EC")]
#[inline]
pub fn _0xf2713a2fa9ed06ec(p0: i32) -> Entity {
    invoke(0xF2713A2FA9ED06EC, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xF29380B47E3A6801` — Native ID `0xF29380B47E3A6801` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF29380B47E3A6801`
/// - C++ signature: `Hash _0xF29380B47E3A6801(int p0)`
#[doc(alias = "_0xF29380B47E3A6801")]
#[doc(alias = "N_0xF29380B47E3A6801")]
#[inline]
pub fn _0xf29380b47e3a6801(p0: i32) -> Hash {
    invoke(0xF29380B47E3A6801, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xF3C87E2F9F2FF6B1` — Native ID `0xF3C87E2F9F2FF6B1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF3C87E2F9F2FF6B1`
/// - C++ signature: `int _0xF3C87E2F9F2FF6B1()`
#[doc(alias = "_0xF3C87E2F9F2FF6B1")]
#[doc(alias = "N_0xF3C87E2F9F2FF6B1")]
#[inline]
pub fn _0xf3c87e2f9f2ff6b1() -> i32 {
    invoke(0xF3C87E2F9F2FF6B1, |_| {})
}

/// `PLAYER::_0xF43518F1377A2AB1` — Native ID `0xF43518F1377A2AB1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF43518F1377A2AB1`
/// - C++ signature: `BOOL _0xF43518F1377A2AB1()`
#[doc(alias = "_0xF43518F1377A2AB1")]
#[doc(alias = "N_0xF43518F1377A2AB1")]
#[inline]
pub fn _0xf43518f1377a2ab1() -> bool {
    invoke(0xF43518F1377A2AB1, |_| {})
}

/// `PLAYER::_0xF4450B5400C2BB2D` — Native ID `0xF4450B5400C2BB2D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF4450B5400C2BB2D`
/// - C++ signature: `void _0xF4450B5400C2BB2D(Hash p0)`
#[doc(alias = "_0xF4450B5400C2BB2D")]
#[doc(alias = "N_0xF4450B5400C2BB2D")]
#[inline]
pub fn _0xf4450b5400c2bb2d(p0: Hash) {
    invoke(0xF4450B5400C2BB2D, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xF48DDC9DEA4ABEAA` — Native ID `0xF48DDC9DEA4ABEAA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF48DDC9DEA4ABEAA`
/// - C++ signature: `void _0xF48DDC9DEA4ABEAA(int p0, Any p1)`
#[doc(alias = "_0xF48DDC9DEA4ABEAA")]
#[doc(alias = "N_0xF48DDC9DEA4ABEAA")]
#[inline]
pub fn _0xf48ddc9dea4abeaa(p0: i32, p1: Any) {
    invoke(0xF48DDC9DEA4ABEAA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xF4E59044312A85F6` — Native ID `0xF4E59044312A85F6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF4E59044312A85F6`
/// - C++ signature: `void _0xF4E59044312A85F6(int p0)`
#[doc(alias = "_0xF4E59044312A85F6")]
#[doc(alias = "N_0xF4E59044312A85F6")]
#[inline]
pub fn _0xf4e59044312a85f6(p0: i32) {
    invoke(0xF4E59044312A85F6, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xF5232E6708E87849` — Native ID `0xF5232E6708E87849` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF5232E6708E87849`
/// - C++ signature: `Any _0xF5232E6708E87849(Any p0, int p1, Any p2, int p3)`
#[doc(alias = "_0xF5232E6708E87849")]
#[doc(alias = "N_0xF5232E6708E87849")]
#[inline]
pub fn _0xf5232e6708e87849(p0: Any, p1: i32, p2: Any, p3: i32) -> Any {
    invoke(0xF5232E6708E87849, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_0xF5D69687CA910266` — Native ID `0xF5D69687CA910266` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF5D69687CA910266`
/// - C++ signature: `void _0xF5D69687CA910266(Entity p0, int p1, float p2)`
#[doc(alias = "_0xF5D69687CA910266")]
#[doc(alias = "N_0xF5D69687CA910266")]
#[inline]
pub fn _0xf5d69687ca910266(p0: Entity, p1: i32, p2: f32) {
    invoke(0xF5D69687CA910266, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xF634C00BC3BB6355` — Native ID `0xF634C00BC3BB6355` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF634C00BC3BB6355`
/// - C++ signature: `void _0xF634C00BC3BB6355(int p0, int p1)`
#[doc(alias = "_0xF634C00BC3BB6355")]
#[doc(alias = "N_0xF634C00BC3BB6355")]
#[inline]
pub fn _0xf634c00bc3bb6355(p0: i32, p1: i32) {
    invoke(0xF634C00BC3BB6355, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xF646A4510EBC893F` — Native ID `0xF646A4510EBC893F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF646A4510EBC893F`
/// - C++ signature: `void _0xF646A4510EBC893F(int p0, BOOL p1)`
#[doc(alias = "_0xF646A4510EBC893F")]
#[doc(alias = "N_0xF646A4510EBC893F")]
#[inline]
pub fn _0xf646a4510ebc893f(p0: i32, p1: bool) {
    invoke(0xF646A4510EBC893F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xF6D6BFE6D03EA251` — Native ID `0xF6D6BFE6D03EA251` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF6D6BFE6D03EA251`
/// - C++ signature: `void _0xF6D6BFE6D03EA251(Entity p0, int p1, Any p2)`
#[doc(alias = "_0xF6D6BFE6D03EA251")]
#[doc(alias = "N_0xF6D6BFE6D03EA251")]
#[inline]
pub fn _0xf6d6bfe6d03ea251(p0: Entity, p1: i32, p2: Any) {
    invoke(0xF6D6BFE6D03EA251, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xF707E2C0E9A5A84B` — Native ID `0xF707E2C0E9A5A84B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF707E2C0E9A5A84B`
/// - C++ signature: `void _0xF707E2C0E9A5A84B(Entity p0)`
#[doc(alias = "_0xF707E2C0E9A5A84B")]
#[doc(alias = "N_0xF707E2C0E9A5A84B")]
#[inline]
pub fn _0xf707e2c0e9a5a84b(p0: Entity) {
    invoke(0xF707E2C0E9A5A84B, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xF7EA3C00D74A1F86` — Native ID `0xF7EA3C00D74A1F86` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF7EA3C00D74A1F86`
/// - C++ signature: `BOOL _0xF7EA3C00D74A1F86(Entity p0)`
#[doc(alias = "_0xF7EA3C00D74A1F86")]
#[doc(alias = "N_0xF7EA3C00D74A1F86")]
#[inline]
pub fn _0xf7ea3c00d74a1f86(p0: Entity) -> bool {
    invoke(0xF7EA3C00D74A1F86, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xF876C0378780331F` — Native ID `0xF876C0378780331F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF876C0378780331F`
/// - C++ signature: `void _0xF876C0378780331F(int p0, float p1, float p2)`
#[doc(alias = "_0xF876C0378780331F")]
#[doc(alias = "N_0xF876C0378780331F")]
#[inline]
pub fn _0xf876c0378780331f(p0: i32, p1: f32, p2: f32) {
    invoke(0xF876C0378780331F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_0xF9576EEE796A546A` — Native ID `0xF9576EEE796A546A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF9576EEE796A546A`
/// - C++ signature: `void _0xF9576EEE796A546A(Entity p0, int p1)`
#[doc(alias = "_0xF9576EEE796A546A")]
#[doc(alias = "N_0xF9576EEE796A546A")]
#[inline]
pub fn _0xf9576eee796a546a(p0: Entity, p1: i32) {
    invoke(0xF9576EEE796A546A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xFA3EA7E79BDE845D` — Native ID `0xFA3EA7E79BDE845D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFA3EA7E79BDE845D`
/// - C++ signature: `void _0xFA3EA7E79BDE845D(Hash p0)`
#[doc(alias = "_0xFA3EA7E79BDE845D")]
#[doc(alias = "N_0xFA3EA7E79BDE845D")]
#[inline]
pub fn _0xfa3ea7e79bde845d(p0: Hash) {
    invoke(0xFA3EA7E79BDE845D, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xFB6FD02E5B5417ED` — Native ID `0xFB6FD02E5B5417ED` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFB6FD02E5B5417ED`
/// - C++ signature: `void _0xFB6FD02E5B5417ED(Entity p0, float p1)`
#[doc(alias = "_0xFB6FD02E5B5417ED")]
#[doc(alias = "N_0xFB6FD02E5B5417ED")]
#[inline]
pub fn _0xfb6fd02e5b5417ed(p0: Entity, p1: f32) {
    invoke(0xFB6FD02E5B5417ED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xFB7F68BFFB948678` — Native ID `0xFB7F68BFFB948678` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFB7F68BFFB948678`
/// - C++ signature: `BOOL _0xFB7F68BFFB948678(Entity p0)`
#[doc(alias = "_0xFB7F68BFFB948678")]
#[doc(alias = "N_0xFB7F68BFFB948678")]
#[inline]
pub fn _0xfb7f68bffb948678(p0: Entity) -> bool {
    invoke(0xFB7F68BFFB948678, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xFB9613A8A15AECAF` — Native ID `0xFB9613A8A15AECAF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFB9613A8A15AECAF`
/// - C++ signature: `void _0xFB9613A8A15AECAF(int p0, int p1)`
#[doc(alias = "_0xFB9613A8A15AECAF")]
#[doc(alias = "N_0xFB9613A8A15AECAF")]
#[inline]
pub fn _0xfb9613a8a15aecaf(p0: i32, p1: i32) {
    invoke(0xFB9613A8A15AECAF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xFC9DAA97C5BAA3B1` — Native ID `0xFC9DAA97C5BAA3B1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFC9DAA97C5BAA3B1`
/// - C++ signature: `BOOL _0xFC9DAA97C5BAA3B1()`
#[doc(alias = "_0xFC9DAA97C5BAA3B1")]
#[doc(alias = "N_0xFC9DAA97C5BAA3B1")]
#[inline]
pub fn _0xfc9daa97c5baa3b1() -> bool {
    invoke(0xFC9DAA97C5BAA3B1, |_| {})
}

/// `PLAYER::_0xFCF65A8A1F781AF0` — Native ID `0xFCF65A8A1F781AF0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFCF65A8A1F781AF0`
/// - C++ signature: `float _0xFCF65A8A1F781AF0(int p0)`
#[doc(alias = "_0xFCF65A8A1F781AF0")]
#[doc(alias = "N_0xFCF65A8A1F781AF0")]
#[inline]
pub fn _0xfcf65a8a1f781af0(p0: i32) -> f32 {
    invoke(0xFCF65A8A1F781AF0, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_0xFD87F42BFDE69021` — Native ID `0xFD87F42BFDE69021` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFD87F42BFDE69021`
/// - C++ signature: `void _0xFD87F42BFDE69021(int p0, BOOL p1)`
#[doc(alias = "_0xFD87F42BFDE69021")]
#[doc(alias = "N_0xFD87F42BFDE69021")]
#[inline]
pub fn _0xfd87f42bfde69021(p0: i32, p1: bool) {
    invoke(0xFD87F42BFDE69021, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xFF04DAC2F12D72B5` — Native ID `0xFF04DAC2F12D72B5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFF04DAC2F12D72B5`
/// - C++ signature: `void _0xFF04DAC2F12D72B5(int p0, int p1, int p2, int p3, int p4, float p5)`
#[doc(alias = "_0xFF04DAC2F12D72B5")]
#[doc(alias = "N_0xFF04DAC2F12D72B5")]
#[inline]
pub fn _0xff04dac2f12d72b5(p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: f32) {
    invoke(0xFF04DAC2F12D72B5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PLAYER::_0xFFE8FBF09FF2555D` — Native ID `0xFFE8FBF09FF2555D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFFE8FBF09FF2555D`
/// - C++ signature: `void _0xFFE8FBF09FF2555D(Any p0, int p1)`
#[doc(alias = "_0xFFE8FBF09FF2555D")]
#[doc(alias = "N_0xFFE8FBF09FF2555D")]
#[inline]
pub fn _0xffe8fbf09ff2555d(p0: Any, p1: i32) {
    invoke(0xFFE8FBF09FF2555D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_0xFFF1E79D2F051FFC` — Native ID `0xFFF1E79D2F051FFC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFFF1E79D2F051FFC`
/// - C++ signature: `void _0xFFF1E79D2F051FFC(int p0, float p1)`
#[doc(alias = "_0xFFF1E79D2F051FFC")]
#[doc(alias = "N_0xFFF1E79D2F051FFC")]
#[inline]
pub fn _0xfff1e79d2f051ffc(p0: i32, p1: f32) {
    invoke(0xFFF1E79D2F051FFC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_DISABLE_PLAYER_INTERACTIVE_FOCUS_PRESET` — Native ID `0xBDA0EE0E3985B6EF` (`guide`).
///
/// - FiveM Lua alias: `_DisablePlayerInteractiveFocusPreset`
/// - C++ signature: `void _DISABLE_PLAYER_INTERACTIVE_FOCUS_PRESET(int p0, int p1)`
#[doc(alias = "_DISABLE_PLAYER_INTERACTIVE_FOCUS_PRESET")]
#[doc(alias = "_DisablePlayerInteractiveFocusPreset")]
#[inline]
pub fn _disable_player_interactive_focus_preset(p0: i32, p1: i32) {
    invoke(0xBDA0EE0E3985B6EF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_GET_CONSTRUCTED_DISCOVERED_CHARACTER_NAME` — Native ID `0xDC3E99DC717BEE65` (`guide`).
///
/// - FiveM Lua alias: `_GetConstructedDiscoveredCharacterName`
/// - C++ signature: `Hash _GET_CONSTRUCTED_DISCOVERED_CHARACTER_NAME(Hash p0, int p1, Hash p2)`
#[doc(alias = "_GET_CONSTRUCTED_DISCOVERED_CHARACTER_NAME")]
#[doc(alias = "_GetConstructedDiscoveredCharacterName")]
#[inline]
pub fn _get_constructed_discovered_character_name(p0: Hash, p1: i32, p2: Hash) -> Hash {
    invoke(0xDC3E99DC717BEE65, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_GET_HAS_PLAYER_DISCOVERED_CHARACTER_NAME_SP` — Native ID `0x84F88E65F88D0782` (`guide`).
///
/// - FiveM Lua alias: `_GetHasPlayerDiscoveredCharacterNameSp`
/// - C++ signature: `BOOL _GET_HAS_PLAYER_DISCOVERED_CHARACTER_NAME_SP(int p0, int p1, Hash p2)`
#[doc(alias = "_GET_HAS_PLAYER_DISCOVERED_CHARACTER_NAME_SP")]
#[doc(alias = "_GetHasPlayerDiscoveredCharacterNameSp")]
#[inline]
pub fn _get_has_player_discovered_character_name_sp(p0: i32, p1: i32, p2: Hash) -> bool {
    invoke(0x84F88E65F88D0782, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_GET_PLAYER_FREE_AIM_CLOSEST_ENTITY` — Native ID `0x13EB5E998516C3BA` (`guide`).
///
/// - FiveM Lua alias: `_GetPlayerFreeAimClosestEntity`
/// - C++ signature: `BOOL _GET_PLAYER_FREE_AIM_CLOSEST_ENTITY(int p0, Any p1)`
#[doc(alias = "_GET_PLAYER_FREE_AIM_CLOSEST_ENTITY")]
#[doc(alias = "_GetPlayerFreeAimClosestEntity")]
#[inline]
pub fn _get_player_free_aim_closest_entity(p0: i32, p1: Any) -> bool {
    invoke(0x13EB5E998516C3BA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_IS_PLAYER_FREE_FOCUSING` — Native ID `0xF8F71B7DE5AE4019` (`guide`).
///
/// - FiveM Lua alias: `_IsPlayerFreeFocusing`
/// - C++ signature: `BOOL _IS_PLAYER_FREE_FOCUSING(int p0)`
#[doc(alias = "_IS_PLAYER_FREE_FOCUSING")]
#[doc(alias = "_IsPlayerFreeFocusing")]
#[inline]
pub fn _is_player_free_focusing(p0: i32) -> bool {
    invoke(0xF8F71B7DE5AE4019, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_MODIFY_INFINITE_TRAIL_VISION` — Native ID `0x4FA3C27CD75EC409` (`guide`).
///
/// - FiveM Lua alias: `_ModifyInfiniteTrailVision`
/// - C++ signature: `void _MODIFY_INFINITE_TRAIL_VISION(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_MODIFY_INFINITE_TRAIL_VISION")]
#[doc(alias = "_ModifyInfiniteTrailVision")]
#[inline]
pub fn _modify_infinite_trail_vision(p0: Entity, p1: i32, p2: bool) {
    invoke(0x4FA3C27CD75EC409, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_MODIFY_PLAYER_UI_PROMPT` — Native ID `0x0F91BE31F8AE2B9E` (`guide`).
///
/// - FiveM Lua alias: `_ModifyPlayerUiPrompt`
/// - C++ signature: `void _MODIFY_PLAYER_UI_PROMPT(int p0, Hash p1, int p2, BOOL p3)`
#[doc(alias = "_MODIFY_PLAYER_UI_PROMPT")]
#[doc(alias = "_ModifyPlayerUiPrompt")]
#[inline]
pub fn _modify_player_ui_prompt(p0: i32, p1: Hash, p2: i32, p3: bool) {
    invoke(0x0F91BE31F8AE2B9E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PLAYER::_MODIFY_PLAYER_UI_PROMPT_FOR_PED` — Native ID `0x0658B9CA5C24C812` (`guide`).
///
/// - FiveM Lua alias: `_ModifyPlayerUiPromptForPed`
/// - C++ signature: `void _MODIFY_PLAYER_UI_PROMPT_FOR_PED(int p0, Entity p1, Hash p2, int p3, BOOL p4)`
#[doc(alias = "_MODIFY_PLAYER_UI_PROMPT_FOR_PED")]
#[doc(alias = "_ModifyPlayerUiPromptForPed")]
#[inline]
pub fn _modify_player_ui_prompt_for_ped(p0: i32, p1: Entity, p2: Hash, p3: i32, p4: bool) {
    invoke(0x0658B9CA5C24C812, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::_SET_AI_PLAYER_DEFENSE_MODIFIER_AGAINST_AI` — Native ID `0x6C50D96D6EBF8E00` (`guide`).
///
/// - FiveM Lua alias: `_SetAiPlayerDefenseModifierAgainstAi`
/// - C++ signature: `void _SET_AI_PLAYER_DEFENSE_MODIFIER_AGAINST_AI(int p0, float p1)`
#[doc(alias = "_SET_AI_PLAYER_DEFENSE_MODIFIER_AGAINST_AI")]
#[doc(alias = "_SetAiPlayerDefenseModifierAgainstAi")]
#[inline]
pub fn _set_ai_player_defense_modifier_against_ai(p0: i32, p1: f32) {
    invoke(0x6C50D96D6EBF8E00, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_SET_DISABLE_PLAYER_WANTED_LEVEL` — Native ID `0xC6E004E4798B2EC7` (`guide`).
///
/// - FiveM Lua alias: `_SetDisablePlayerWantedLevel`
/// - C++ signature: `void _SET_DISABLE_PLAYER_WANTED_LEVEL(Entity p0, BOOL p1)`
#[doc(alias = "_SET_DISABLE_PLAYER_WANTED_LEVEL")]
#[doc(alias = "_SetDisablePlayerWantedLevel")]
#[inline]
pub fn _set_disable_player_wanted_level(p0: Entity, p1: bool) {
    invoke(0xC6E004E4798B2EC7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_SET_MAX_WANTED_LEVEL_2` — Native ID `0xEA51341D15921F32` (`guide`).
///
/// - FiveM Lua alias: `_SetMaxWantedLevel2`
/// - C++ signature: `void _SET_MAX_WANTED_LEVEL_2(int p0)`
#[doc(alias = "_SET_MAX_WANTED_LEVEL_2")]
#[doc(alias = "_SetMaxWantedLevel2")]
#[inline]
pub fn _set_max_wanted_level_2(p0: i32) {
    invoke(0xEA51341D15921F32, |args| {
        push_arg(args, &p0);
    })
}

/// `PLAYER::_SET_PLAYER_CAN_PICKUP_HAT` — Native ID `0x109F8E3B535BA223` (`guide`).
///
/// - FiveM Lua alias: `_SetPlayerCanPickupHat`
/// - C++ signature: `void _SET_PLAYER_CAN_PICKUP_HAT(int p0, BOOL p1)`
#[doc(alias = "_SET_PLAYER_CAN_PICKUP_HAT")]
#[doc(alias = "_SetPlayerCanPickupHat")]
#[inline]
pub fn _set_player_can_pickup_hat(p0: i32, p1: bool) {
    invoke(0x109F8E3B535BA223, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_SET_PLAYER_DEAD_EYE_AURA_BY_HASH` — Native ID `0xD7A5B49889717E51` (`guide`).
///
/// - FiveM Lua alias: `_SetPlayerDeadEyeAuraByHash`
/// - C++ signature: `void _SET_PLAYER_DEAD_EYE_AURA_BY_HASH(Entity p0, int p1, Hash p2)`
#[doc(alias = "_SET_PLAYER_DEAD_EYE_AURA_BY_HASH")]
#[doc(alias = "_SetPlayerDeadEyeAuraByHash")]
#[inline]
pub fn _set_player_dead_eye_aura_by_hash(p0: Entity, p1: i32, p2: Hash) {
    invoke(0xD7A5B49889717E51, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_SET_PLAYER_DEFENSE_TYPE_MODIFIER` — Native ID `0x1AC032FA6C0B6635` (`guide`).
///
/// - FiveM Lua alias: `_SetPlayerDefenseTypeModifier`
/// - C++ signature: `void _SET_PLAYER_DEFENSE_TYPE_MODIFIER(int p0, int p1, float p2)`
#[doc(alias = "_SET_PLAYER_DEFENSE_TYPE_MODIFIER")]
#[doc(alias = "_SetPlayerDefenseTypeModifier")]
#[inline]
pub fn _set_player_defense_type_modifier(p0: i32, p1: i32, p2: f32) {
    invoke(0x1AC032FA6C0B6635, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_SET_PLAYER_HAS_DISCOVERED_CHARACTER_NAME_SP` — Native ID `0x920468BD6B92B932` (`guide`).
///
/// - FiveM Lua alias: `_SetPlayerHasDiscoveredCharacterNameSp`
/// - C++ signature: `void _SET_PLAYER_HAS_DISCOVERED_CHARACTER_NAME_SP(int p0, int p1, Hash p2, BOOL p3, BOOL p4)`
#[doc(alias = "_SET_PLAYER_HAS_DISCOVERED_CHARACTER_NAME_SP")]
#[doc(alias = "_SetPlayerHasDiscoveredCharacterNameSp")]
#[inline]
pub fn _set_player_has_discovered_character_name_sp(p0: i32, p1: i32, p2: Hash, p3: bool, p4: bool) {
    invoke(0x920468BD6B92B932, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PLAYER::_SET_PLAYER_LOCAL_ACCURACY_FLOOR_MODIFIER` — Native ID `0x04319582B1596E77` (`guide`).
///
/// - FiveM Lua alias: `_SetPlayerLocalAccuracyFloorModifier`
/// - C++ signature: `void _SET_PLAYER_LOCAL_ACCURACY_FLOOR_MODIFIER(int p0, float p1)`
#[doc(alias = "_SET_PLAYER_LOCAL_ACCURACY_FLOOR_MODIFIER")]
#[doc(alias = "_SetPlayerLocalAccuracyFloorModifier")]
#[inline]
pub fn _set_player_local_accuracy_floor_modifier(p0: i32, p1: f32) {
    invoke(0x04319582B1596E77, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_SET_SHOW_INFO_CARD` — Native ID `0x4C0C8FDC23977D64` (`guide`).
///
/// - FiveM Lua alias: `_SetShowInfoCard`
/// - C++ signature: `void _SET_SHOW_INFO_CARD(int p0, BOOL p1)`
#[doc(alias = "_SET_SHOW_INFO_CARD")]
#[doc(alias = "_SetShowInfoCard")]
#[inline]
pub fn _set_show_info_card(p0: i32, p1: bool) {
    invoke(0x4C0C8FDC23977D64, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_SET_SPECIAL_ABILITY_TYPE` — Native ID `0x5FA523DCFF45CCC2` (`guide`).
///
/// - FiveM Lua alias: `_SetSpecialAbilityType`
/// - C++ signature: `void _SET_SPECIAL_ABILITY_TYPE(Entity p0, int p1, int p2)`
#[doc(alias = "_SET_SPECIAL_ABILITY_TYPE")]
#[doc(alias = "_SetSpecialAbilityType")]
#[inline]
pub fn _set_special_ability_type(p0: Entity, p1: i32, p2: i32) {
    invoke(0x5FA523DCFF45CCC2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PLAYER::_SPECIAL_ABILITY_SET_ACTIVATE` — Native ID `0xD4EA5753445EBFF9` (`guide`).
///
/// - FiveM Lua alias: `_SpecialAbilitySetActivate`
/// - C++ signature: `void _SPECIAL_ABILITY_SET_ACTIVATE(Entity p0, int p1)`
#[doc(alias = "_SPECIAL_ABILITY_SET_ACTIVATE")]
#[doc(alias = "_SpecialAbilitySetActivate")]
#[inline]
pub fn _special_ability_set_activate(p0: Entity, p1: i32) {
    invoke(0xD4EA5753445EBFF9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PLAYER::_SPECIAL_ABILITY_SET_DISABLED` — Native ID `0x10FE878A519C8447` (`guide`).
///
/// - FiveM Lua alias: `_SpecialAbilitySetDisabled`
/// - C++ signature: `void _SPECIAL_ABILITY_SET_DISABLED(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_SPECIAL_ABILITY_SET_DISABLED")]
#[doc(alias = "_SpecialAbilitySetDisabled")]
#[inline]
pub fn _special_ability_set_disabled(p0: Entity, p1: i32, p2: bool) {
    invoke(0x10FE878A519C8447, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
