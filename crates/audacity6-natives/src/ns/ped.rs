//! GTA VI `PED` native functions (720 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `PED::ADD_RELATIONSHIP_GROUP` — Native ID `0xD6A6DBC9C781CF9A` (`inferred-medium`).
///
/// - FiveM Lua alias: `AddRelationshipGroup`
/// - C++ signature: `BOOL ADD_RELATIONSHIP_GROUP(int p0, Any p1)`
#[doc(alias = "ADD_RELATIONSHIP_GROUP")]
#[doc(alias = "AddRelationshipGroup")]
#[inline]
pub fn add_relationship_group(p0: i32, p1: Any) -> bool {
    invoke(0xD6A6DBC9C781CF9A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::APPLY_DAMAGE_TO_PED` — Native ID `0x29C0E72B968EA831` (`corroborated`).
///
/// - FiveM Lua alias: `ApplyDamageToPed`
/// - C++ signature: `void APPLY_DAMAGE_TO_PED(Entity p0, int p1, int p2, Entity p3, BOOL p4, Hash p5)`
#[doc(alias = "APPLY_DAMAGE_TO_PED")]
#[doc(alias = "ApplyDamageToPed")]
#[inline]
pub fn apply_damage_to_ped(p0: Entity, p1: i32, p2: i32, p3: Entity, p4: bool, p5: Hash) {
    invoke(0x29C0E72B968EA831, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PED::APPLY_PED_BLOOD_DAMAGE_BY_ZONE` — Native ID `0x4D5D9DF525455468` (`inferred-medium`).
///
/// - FiveM Lua alias: `ApplyPedBloodDamageByZone`
/// - C++ signature: `void APPLY_PED_BLOOD_DAMAGE_BY_ZONE(Entity p0, float p1, float p2, float p3, float p4)`
#[doc(alias = "APPLY_PED_BLOOD_DAMAGE_BY_ZONE")]
#[doc(alias = "ApplyPedBloodDamageByZone")]
#[inline]
pub fn apply_ped_blood_damage_by_zone(p0: Entity, p1: f32, p2: f32, p3: f32, p4: f32) {
    invoke(0x4D5D9DF525455468, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::APPLY_PED_DAMAGE_PACK` — Native ID `0x7734F6C0B9206E78` (`corroborated`).
///
/// - FiveM Lua alias: `ApplyPedDamagePack`
/// - C++ signature: `void APPLY_PED_DAMAGE_PACK(Entity p0, Hash p1, float p2, float p3)`
#[doc(alias = "APPLY_PED_DAMAGE_PACK")]
#[doc(alias = "ApplyPedDamagePack")]
#[inline]
pub fn apply_ped_damage_pack(p0: Entity, p1: Hash, p2: f32, p3: f32) {
    invoke(0x7734F6C0B9206E78, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::CAN_PED_IN_COMBAT_SEE_TARGET` — Native ID `0x9EF2F8DE152BD21C` (`corroborated`).
///
/// - FiveM Lua alias: `CanPedInCombatSeeTarget`
/// - C++ signature: `BOOL CAN_PED_IN_COMBAT_SEE_TARGET(Entity p0, Entity p1)`
#[doc(alias = "CAN_PED_IN_COMBAT_SEE_TARGET")]
#[doc(alias = "CanPedInCombatSeeTarget")]
#[inline]
pub fn can_ped_in_combat_see_target(p0: Entity, p1: Entity) -> bool {
    invoke(0x9EF2F8DE152BD21C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::CAN_PED_SEE_PED_CACHED` — Native ID `0x7D27C5CF626B8C34` (`corroborated`).
///
/// - FiveM Lua alias: `CanPedSeePedCached`
/// - C++ signature: `Hash CAN_PED_SEE_PED_CACHED(Entity p0, Entity p1)`
#[doc(alias = "CAN_PED_SEE_PED_CACHED")]
#[doc(alias = "CanPedSeePedCached")]
#[inline]
pub fn can_ped_see_ped_cached(p0: Entity, p1: Entity) -> Hash {
    invoke(0x7D27C5CF626B8C34, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::CLEAR_FACIAL_IDLE_ANIM_OVERRIDE` — Native ID `0xE114E7D08D9DA933` (`corroborated`).
///
/// - FiveM Lua alias: `ClearFacialIdleAnimOverride`
/// - C++ signature: `void CLEAR_FACIAL_IDLE_ANIM_OVERRIDE(Entity p0)`
#[doc(alias = "CLEAR_FACIAL_IDLE_ANIM_OVERRIDE")]
#[doc(alias = "ClearFacialIdleAnimOverride")]
#[inline]
pub fn clear_facial_idle_anim_override(p0: Entity) {
    invoke(0xE114E7D08D9DA933, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::CLEAR_PED_BLOOD_DAMAGE` — Native ID `0x5A5BA7E8701DD98A` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedBloodDamage`
/// - C++ signature: `void CLEAR_PED_BLOOD_DAMAGE(Entity p0)`
#[doc(alias = "CLEAR_PED_BLOOD_DAMAGE")]
#[doc(alias = "ClearPedBloodDamage")]
#[inline]
pub fn clear_ped_blood_damage(p0: Entity) {
    invoke(0x5A5BA7E8701DD98A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::CLEAR_PED_BLOOD_DAMAGE_BY_ZONE` — Native ID `0xABF7260BA91C4873` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedBloodDamageByZone`
/// - C++ signature: `void CLEAR_PED_BLOOD_DAMAGE_BY_ZONE(Entity p0, int p1)`
#[doc(alias = "CLEAR_PED_BLOOD_DAMAGE_BY_ZONE")]
#[doc(alias = "ClearPedBloodDamageByZone")]
#[inline]
pub fn clear_ped_blood_damage_by_zone(p0: Entity, p1: i32) {
    invoke(0xABF7260BA91C4873, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::CLEAR_PED_DAMAGE_DECAL_BY_ZONE` — Native ID `0x1033B5D5ADC38651` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedDamageDecalByZone`
/// - C++ signature: `void CLEAR_PED_DAMAGE_DECAL_BY_ZONE(Entity p0, int p1, int p2)`
#[doc(alias = "CLEAR_PED_DAMAGE_DECAL_BY_ZONE")]
#[doc(alias = "ClearPedDamageDecalByZone")]
#[inline]
pub fn clear_ped_damage_decal_by_zone(p0: Entity, p1: i32, p2: i32) {
    invoke(0x1033B5D5ADC38651, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::CLEAR_PED_ENV_DIRT` — Native ID `0x597BAD5A9A7A26AA` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedEnvDirt`
/// - C++ signature: `void CLEAR_PED_ENV_DIRT(Entity p0)`
#[doc(alias = "CLEAR_PED_ENV_DIRT")]
#[doc(alias = "ClearPedEnvDirt")]
#[inline]
pub fn clear_ped_env_dirt(p0: Entity) {
    invoke(0x597BAD5A9A7A26AA, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::CLEAR_PED_WETNESS` — Native ID `0x255BC181638DF889` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedWetness`
/// - C++ signature: `void CLEAR_PED_WETNESS(Entity p0)`
#[doc(alias = "CLEAR_PED_WETNESS")]
#[doc(alias = "ClearPedWetness")]
#[inline]
pub fn clear_ped_wetness(p0: Entity) {
    invoke(0x255BC181638DF889, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::CLEAR_RAGDOLL_BLOCKING_FLAGS` — Native ID `0x302FF5B42792EFE0` (`corroborated`).
///
/// - FiveM Lua alias: `ClearRagdollBlockingFlags`
/// - C++ signature: `void CLEAR_RAGDOLL_BLOCKING_FLAGS(Entity p0, Hash p1)`
#[doc(alias = "CLEAR_RAGDOLL_BLOCKING_FLAGS")]
#[doc(alias = "ClearRagdollBlockingFlags")]
#[inline]
pub fn clear_ragdoll_blocking_flags(p0: Entity, p1: Hash) {
    invoke(0x302FF5B42792EFE0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::COUNT_PEDS_IN_COMBAT_WITH_TARGET` — Native ID `0x72FB8748ABF848D7` (`corroborated`).
///
/// - FiveM Lua alias: `CountPedsInCombatWithTarget`
/// - C++ signature: `int COUNT_PEDS_IN_COMBAT_WITH_TARGET(Entity p0, Hash p1)`
#[doc(alias = "COUNT_PEDS_IN_COMBAT_WITH_TARGET")]
#[doc(alias = "CountPedsInCombatWithTarget")]
#[inline]
pub fn count_peds_in_combat_with_target(p0: Entity, p1: Hash) -> i32 {
    invoke(0x72FB8748ABF848D7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::COUNT_PEDS_IN_COMBAT_WITH_TARGET_WITHIN_RADIUS` — Native ID `0xF54FF834CC94C2DF` (`corroborated`).
///
/// - FiveM Lua alias: `CountPedsInCombatWithTargetWithinRadius`
/// - C++ signature: `int COUNT_PEDS_IN_COMBAT_WITH_TARGET_WITHIN_RADIUS(Entity p0, Vector3 p1, float p2, int p3)`
#[doc(alias = "COUNT_PEDS_IN_COMBAT_WITH_TARGET_WITHIN_RADIUS")]
#[doc(alias = "CountPedsInCombatWithTargetWithinRadius")]
#[inline]
pub fn count_peds_in_combat_with_target_within_radius(p0: Entity, p1: Vector3, p2: f32, p3: i32) -> i32 {
    invoke(0xF54FF834CC94C2DF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::CREATE_GROUP` — Native ID `0xF011E5C26FC8F141` (`corroborated`).
///
/// - FiveM Lua alias: `CreateGroup`
/// - C++ signature: `Entity CREATE_GROUP(int p0)`
#[doc(alias = "CREATE_GROUP")]
#[doc(alias = "CreateGroup")]
#[inline]
pub fn create_group(p0: i32) -> Entity {
    invoke(0xF011E5C26FC8F141, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::DELETE_PED` — Native ID `0x066C9A3A33F10EBF` (`corroborated`).
///
/// - FiveM Lua alias: `DeletePed`
/// - C++ signature: `void DELETE_PED(Any p0)`
#[doc(alias = "DELETE_PED")]
#[doc(alias = "DeletePed")]
#[inline]
pub fn delete_ped(p0: Any) {
    invoke(0x066C9A3A33F10EBF, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::DETACH_CARRIABLE_ENTITY` — Native ID `0x7E308D8712FF28D0` (`corroborated`).
///
/// - FiveM Lua alias: `DetachCarriableEntity`
/// - C++ signature: `void DETACH_CARRIABLE_ENTITY(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "DETACH_CARRIABLE_ENTITY")]
#[doc(alias = "DetachCarriableEntity")]
#[inline]
pub fn detach_carriable_entity(p0: Entity, p1: bool, p2: bool) {
    invoke(0x7E308D8712FF28D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::DISABLE_PED_HEATSCALE_OVERRIDE` — Native ID `0xD23837F020F51507` (`inferred-medium`).
///
/// - FiveM Lua alias: `DisablePedHeatscaleOverride`
/// - C++ signature: `void DISABLE_PED_HEATSCALE_OVERRIDE(Entity p0)`
#[doc(alias = "DISABLE_PED_HEATSCALE_OVERRIDE")]
#[doc(alias = "DisablePedHeatscaleOverride")]
#[inline]
pub fn disable_ped_heatscale_override(p0: Entity) {
    invoke(0xD23837F020F51507, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::DISABLE_PED_INJURED_ON_GROUND_BEHAVIOUR` — Native ID `0x31DD415D8CC3782B` (`corroborated`).
///
/// - FiveM Lua alias: `DisablePedInjuredOnGroundBehaviour`
/// - C++ signature: `void DISABLE_PED_INJURED_ON_GROUND_BEHAVIOUR(Entity p0)`
#[doc(alias = "DISABLE_PED_INJURED_ON_GROUND_BEHAVIOUR")]
#[doc(alias = "DisablePedInjuredOnGroundBehaviour")]
#[inline]
pub fn disable_ped_injured_on_ground_behaviour(p0: Entity) {
    invoke(0x31DD415D8CC3782B, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::DOES_GROUP_EXIST` — Native ID `0x060BF4418394F3DD` (`corroborated`).
///
/// - FiveM Lua alias: `DoesGroupExist`
/// - C++ signature: `BOOL DOES_GROUP_EXIST(Entity p0)`
#[doc(alias = "DOES_GROUP_EXIST")]
#[doc(alias = "DoesGroupExist")]
#[inline]
pub fn does_group_exist(p0: Entity) -> bool {
    invoke(0x060BF4418394F3DD, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::DROP_AMBIENT_PROP` — Native ID `0x16949799D9A3FD3A` (`inferred-medium`).
///
/// - FiveM Lua alias: `DropAmbientProp`
/// - C++ signature: `void DROP_AMBIENT_PROP(Entity p0)`
#[doc(alias = "DROP_AMBIENT_PROP")]
#[doc(alias = "DropAmbientProp")]
#[inline]
pub fn drop_ambient_prop(p0: Entity) {
    invoke(0x16949799D9A3FD3A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::EXPLODE_PED_HEAD` — Native ID `0x5C72F0C5D2FA312C` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `ExplodePedHead`
/// - C++ signature: `void EXPLODE_PED_HEAD(Entity p0, Hash p1)`
#[doc(alias = "EXPLODE_PED_HEAD")]
#[doc(alias = "ExplodePedHead")]
#[inline]
pub fn explode_ped_head(p0: Entity, p1: Hash) {
    invoke(0x5C72F0C5D2FA312C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::FIND_ALL_ATTACHED_CARRIABLE_ENTITIES` — Native ID `0xC5BC713F4A53174D` (`corroborated`).
///
/// - FiveM Lua alias: `FindAllAttachedCarriableEntities`
/// - C++ signature: `void FIND_ALL_ATTACHED_CARRIABLE_ENTITIES(Entity p0, int p1)`
#[doc(alias = "FIND_ALL_ATTACHED_CARRIABLE_ENTITIES")]
#[doc(alias = "FindAllAttachedCarriableEntities")]
#[inline]
pub fn find_all_attached_carriable_entities(p0: Entity, p1: i32) {
    invoke(0xC5BC713F4A53174D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::FORCE_INSTANT_LEG_IK_SETUP` — Native ID `0x0592F83B12C38952` (`corroborated`).
///
/// - FiveM Lua alias: `ForceInstantLegIkSetup`
/// - C++ signature: `void FORCE_INSTANT_LEG_IK_SETUP(Entity p0)`
#[doc(alias = "FORCE_INSTANT_LEG_IK_SETUP")]
#[doc(alias = "ForceInstantLegIkSetup")]
#[inline]
pub fn force_instant_leg_ik_setup(p0: Entity) {
    invoke(0x0592F83B12C38952, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::FORCE_PED_AI_AND_ANIMATION_UPDATE` — Native ID `0xEDB7D5E5DDF7BC7F` (`corroborated`).
///
/// - FiveM Lua alias: `ForcePedAiAndAnimationUpdate`
/// - C++ signature: `void FORCE_PED_AI_AND_ANIMATION_UPDATE(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "FORCE_PED_AI_AND_ANIMATION_UPDATE")]
#[doc(alias = "ForcePedAiAndAnimationUpdate")]
#[inline]
pub fn force_ped_ai_and_animation_update(p0: Entity, p1: bool, p2: bool) {
    invoke(0xEDB7D5E5DDF7BC7F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::FORCE_PED_MOTION_STATE` — Native ID `0xB0A8F2350D769A2F` (`corroborated`).
///
/// - FiveM Lua alias: `ForcePedMotionState`
/// - C++ signature: `BOOL FORCE_PED_MOTION_STATE(Entity p0, Hash p1, BOOL p2, int p3, BOOL p4)`
#[doc(alias = "FORCE_PED_MOTION_STATE")]
#[doc(alias = "ForcePedMotionState")]
#[inline]
pub fn force_ped_motion_state(p0: Entity, p1: Hash, p2: bool, p3: i32, p4: bool) -> bool {
    invoke(0xB0A8F2350D769A2F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::FORCE_PED_TO_OPEN_PARACHUTE` — Native ID `0xF4B8DDDEE91BD17F` (`corroborated`).
///
/// - FiveM Lua alias: `ForcePedToOpenParachute`
/// - C++ signature: `void FORCE_PED_TO_OPEN_PARACHUTE(Entity p0)`
#[doc(alias = "FORCE_PED_TO_OPEN_PARACHUTE")]
#[doc(alias = "ForcePedToOpenParachute")]
#[inline]
pub fn force_ped_to_open_parachute(p0: Entity) {
    invoke(0xF4B8DDDEE91BD17F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_CLOSEST_PED` — Native ID `0x58807E9B3CC54789` (`corroborated`).
///
/// - FiveM Lua alias: `GetClosestPed`
/// - C++ signature: `BOOL GET_CLOSEST_PED(Vector3 p0, float p1, BOOL p2, BOOL p3, Any p4, BOOL p5, BOOL p6, BOOL p7, BOOL p8)`
#[doc(alias = "GET_CLOSEST_PED")]
#[doc(alias = "GetClosestPed")]
#[inline]
pub fn get_closest_ped(p0: Vector3, p1: f32, p2: bool, p3: bool, p4: Any, p5: bool, p6: bool, p7: bool, p8: bool) -> bool {
    invoke(0x58807E9B3CC54789, |args| {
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

/// `PED::GET_COMBAT_FLOAT` — Native ID `0xFAF7F6F5AD20075E` (`corroborated`).
///
/// - FiveM Lua alias: `GetCombatFloat`
/// - C++ signature: `float GET_COMBAT_FLOAT(Entity p0, int p1)`
#[doc(alias = "GET_COMBAT_FLOAT")]
#[doc(alias = "GetCombatFloat")]
#[inline]
pub fn get_combat_float(p0: Entity, p1: i32) -> f32 {
    invoke(0xFAF7F6F5AD20075E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_CURRENT_TARGET_FOR_PED` — Native ID `0x6BFF5F4A3299015D` (`corroborated`).
///
/// - FiveM Lua alias: `GetCurrentTargetForPed`
/// - C++ signature: `Entity GET_CURRENT_TARGET_FOR_PED(Entity p0)`
#[doc(alias = "GET_CURRENT_TARGET_FOR_PED")]
#[doc(alias = "GetCurrentTargetForPed")]
#[inline]
pub fn get_current_target_for_ped(p0: Entity) -> Entity {
    invoke(0x6BFF5F4A3299015D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_GROUP_SIZE` — Native ID `0xA35F65BA7219601C` (`corroborated`).
///
/// - FiveM Lua alias: `GetGroupSize`
/// - C++ signature: `void GET_GROUP_SIZE(Entity p0, Any p1, Any p2)`
#[doc(alias = "GET_GROUP_SIZE")]
#[doc(alias = "GetGroupSize")]
#[inline]
pub fn get_group_size(p0: Entity, p1: Any, p2: Any) {
    invoke(0xA35F65BA7219601C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::GET_IS_PED_RESPONDING_TO_NEGATIVE_INTERACTION` — Native ID `0x1991F7DB3CDE4539` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetIsPedRespondingToNegativeInteraction`
/// - C++ signature: `BOOL GET_IS_PED_RESPONDING_TO_NEGATIVE_INTERACTION(Entity p0, Entity p1)`
#[doc(alias = "GET_IS_PED_RESPONDING_TO_NEGATIVE_INTERACTION")]
#[doc(alias = "GetIsPedRespondingToNegativeInteraction")]
#[inline]
pub fn get_is_ped_responding_to_negative_interaction(p0: Entity, p1: Entity) -> bool {
    invoke(0x1991F7DB3CDE4539, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_IS_PED_RESPONDING_TO_POSITIVE_INTERACTION` — Native ID `0x14C1554868ED714E` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetIsPedRespondingToPositiveInteraction`
/// - C++ signature: `BOOL GET_IS_PED_RESPONDING_TO_POSITIVE_INTERACTION(Entity p0, Entity p1)`
#[doc(alias = "GET_IS_PED_RESPONDING_TO_POSITIVE_INTERACTION")]
#[doc(alias = "GetIsPedRespondingToPositiveInteraction")]
#[inline]
pub fn get_is_ped_responding_to_positive_interaction(p0: Entity, p1: Entity) -> bool {
    invoke(0x14C1554868ED714E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_JACK_TARGET` — Native ID `0x6042CBD2AB795862` (`corroborated`).
///
/// - FiveM Lua alias: `GetJackTarget`
/// - C++ signature: `Entity GET_JACK_TARGET(Entity p0)`
#[doc(alias = "GET_JACK_TARGET")]
#[doc(alias = "GetJackTarget")]
#[inline]
pub fn get_jack_target(p0: Entity) -> Entity {
    invoke(0x6042CBD2AB795862, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_LOOTING_PICKUP_TARGET_ENTITY` — Native ID `0x1BAF6545A8D34CFD` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetLootingPickupTargetEntity`
/// - C++ signature: `Entity GET_LOOTING_PICKUP_TARGET_ENTITY(Entity p0)`
#[doc(alias = "GET_LOOTING_PICKUP_TARGET_ENTITY")]
#[doc(alias = "GetLootingPickupTargetEntity")]
#[inline]
pub fn get_looting_pickup_target_entity(p0: Entity) -> Entity {
    invoke(0x1BAF6545A8D34CFD, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_MELEE_TARGET_FOR_PED` — Native ID `0xED6802C6E75C1611` (`corroborated`).
///
/// - FiveM Lua alias: `GetMeleeTargetForPed`
/// - C++ signature: `Entity GET_MELEE_TARGET_FOR_PED(Entity p0)`
#[doc(alias = "GET_MELEE_TARGET_FOR_PED")]
#[doc(alias = "GetMeleeTargetForPed")]
#[inline]
pub fn get_melee_target_for_ped(p0: Entity) -> Entity {
    invoke(0xED6802C6E75C1611, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PEDS_JACKER` — Native ID `0x93E1FB3064ED723C` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedsJacker`
/// - C++ signature: `Entity GET_PEDS_JACKER(Entity p0)`
#[doc(alias = "GET_PEDS_JACKER")]
#[doc(alias = "GetPedsJacker")]
#[inline]
pub fn get_peds_jacker(p0: Entity) -> Entity {
    invoke(0x93E1FB3064ED723C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_ACCURACY` — Native ID `0x1343F329C80B52A9` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedAccuracy`
/// - C++ signature: `int GET_PED_ACCURACY(Entity p0)`
#[doc(alias = "GET_PED_ACCURACY")]
#[doc(alias = "GetPedAccuracy")]
#[inline]
pub fn get_ped_accuracy(p0: Entity) -> i32 {
    invoke(0x1343F329C80B52A9, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_AS_GROUP_LEADER` — Native ID `0x2A016C13A3319724` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedAsGroupLeader`
/// - C++ signature: `Entity GET_PED_AS_GROUP_LEADER(Entity p0)`
#[doc(alias = "GET_PED_AS_GROUP_LEADER")]
#[doc(alias = "GetPedAsGroupLeader")]
#[inline]
pub fn get_ped_as_group_leader(p0: Entity) -> Entity {
    invoke(0x2A016C13A3319724, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_AS_GROUP_MEMBER` — Native ID `0x30DC1268AEBAAB7C` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedAsGroupMember`
/// - C++ signature: `Entity GET_PED_AS_GROUP_MEMBER(Entity p0, int p1)`
#[doc(alias = "GET_PED_AS_GROUP_MEMBER")]
#[doc(alias = "GetPedAsGroupMember")]
#[inline]
pub fn get_ped_as_group_member(p0: Entity, p1: i32) -> Entity {
    invoke(0x30DC1268AEBAAB7C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_BLACKBOARD_SCRIPT_BOOL` — Native ID `0x6D246732B6ED201B` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedBlackboardScriptBool`
/// - C++ signature: `BOOL GET_PED_BLACKBOARD_SCRIPT_BOOL(Entity p0, int p1)`
#[doc(alias = "GET_PED_BLACKBOARD_SCRIPT_BOOL")]
#[doc(alias = "GetPedBlackboardScriptBool")]
#[inline]
pub fn get_ped_blackboard_script_bool(p0: Entity, p1: i32) -> bool {
    invoke(0x6D246732B6ED201B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_BLACKBOARD_SCRIPT_FLOAT` — Native ID `0xBACEE1485D602FF2` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedBlackboardScriptFloat`
/// - C++ signature: `float GET_PED_BLACKBOARD_SCRIPT_FLOAT(Entity p0, int p1)`
#[doc(alias = "GET_PED_BLACKBOARD_SCRIPT_FLOAT")]
#[doc(alias = "GetPedBlackboardScriptFloat")]
#[inline]
pub fn get_ped_blackboard_script_float(p0: Entity, p1: i32) -> f32 {
    invoke(0xBACEE1485D602FF2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_BLACKBOARD_SCRIPT_INT` — Native ID `0x67070F9848E46E4C` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedBlackboardScriptInt`
/// - C++ signature: `int GET_PED_BLACKBOARD_SCRIPT_INT(Entity p0, int p1)`
#[doc(alias = "GET_PED_BLACKBOARD_SCRIPT_INT")]
#[doc(alias = "GetPedBlackboardScriptInt")]
#[inline]
pub fn get_ped_blackboard_script_int(p0: Entity, p1: i32) -> i32 {
    invoke(0x67070F9848E46E4C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_BONE_COORDS` — Native ID `0xBF1794B1E83F8039` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedBoneCoords`
/// - C++ signature: `Vector3 GET_PED_BONE_COORDS(Entity p0, int p1, Vector3 p2)`
#[doc(alias = "GET_PED_BONE_COORDS")]
#[doc(alias = "GetPedBoneCoords")]
#[inline]
pub fn get_ped_bone_coords(p0: Entity, p1: i32, p2: Vector3) -> Vector3 {
    invoke(0xBF1794B1E83F8039, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::GET_PED_BONE_INDEX` — Native ID `0x41A551CEC0BD72F7` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedBoneIndex`
/// - C++ signature: `int GET_PED_BONE_INDEX(Entity p0, int p1)`
#[doc(alias = "GET_PED_BONE_INDEX")]
#[doc(alias = "GetPedBoneIndex")]
#[inline]
pub fn get_ped_bone_index(p0: Entity, p1: i32) -> i32 {
    invoke(0x41A551CEC0BD72F7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_CAUSE_OF_DEATH` — Native ID `0x4D2D23A6E9001BD5` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedCauseOfDeath`
/// - C++ signature: `Hash GET_PED_CAUSE_OF_DEATH(Entity p0)`
#[doc(alias = "GET_PED_CAUSE_OF_DEATH")]
#[doc(alias = "GetPedCauseOfDeath")]
#[inline]
pub fn get_ped_cause_of_death(p0: Entity) -> Hash {
    invoke(0x4D2D23A6E9001BD5, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_COMBAT_MOVEMENT` — Native ID `0x03514C0A2156DBED` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedCombatMovement`
/// - C++ signature: `int GET_PED_COMBAT_MOVEMENT(Entity p0)`
#[doc(alias = "GET_PED_COMBAT_MOVEMENT")]
#[doc(alias = "GetPedCombatMovement")]
#[inline]
pub fn get_ped_combat_movement(p0: Entity) -> i32 {
    invoke(0x03514C0A2156DBED, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_COMBAT_RANGE` — Native ID `0x2471D05F0626080D` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedCombatRange`
/// - C++ signature: `int GET_PED_COMBAT_RANGE(Entity p0)`
#[doc(alias = "GET_PED_COMBAT_RANGE")]
#[doc(alias = "GetPedCombatRange")]
#[inline]
pub fn get_ped_combat_range(p0: Entity) -> i32 {
    invoke(0x2471D05F0626080D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_CONFIG_FLAG` — Native ID `0x376D4AEC811ACEE7` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedConfigFlag`
/// - C++ signature: `BOOL GET_PED_CONFIG_FLAG(Entity p0, int p1)`
#[doc(alias = "GET_PED_CONFIG_FLAG")]
#[doc(alias = "GetPedConfigFlag")]
#[inline]
pub fn get_ped_config_flag(p0: Entity, p1: i32) -> bool {
    invoke(0x376D4AEC811ACEE7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_CROUCH_MOVEMENT` — Native ID `0x294D59B6750719B8` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetPedCrouchMovement`
/// - C++ signature: `int GET_PED_CROUCH_MOVEMENT(Entity p0, Entity p1)`
#[doc(alias = "GET_PED_CROUCH_MOVEMENT")]
#[doc(alias = "GetPedCrouchMovement")]
#[inline]
pub fn get_ped_crouch_movement(p0: Entity, p1: Entity) -> i32 {
    invoke(0x294D59B6750719B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_CURRENT_MOVE_BLEND_RATIO` — Native ID `0x2D3AC8F409FE9A1E` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedCurrentMoveBlendRatio`
/// - C++ signature: `BOOL GET_PED_CURRENT_MOVE_BLEND_RATIO(Entity p0, Any p1, Any p2)`
#[doc(alias = "GET_PED_CURRENT_MOVE_BLEND_RATIO")]
#[doc(alias = "GetPedCurrentMoveBlendRatio")]
#[inline]
pub fn get_ped_current_move_blend_ratio(p0: Entity, p1: Any, p2: Any) -> bool {
    invoke(0x2D3AC8F409FE9A1E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::GET_PED_DEFENSIVE_AREA_POSITION` — Native ID `0x9226B32EC3F94787` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedDefensiveAreaPosition`
/// - C++ signature: `Vector3 GET_PED_DEFENSIVE_AREA_POSITION(Entity p0, BOOL p1)`
#[doc(alias = "GET_PED_DEFENSIVE_AREA_POSITION")]
#[doc(alias = "GetPedDefensiveAreaPosition")]
#[inline]
pub fn get_ped_defensive_area_position(p0: Entity, p1: bool) -> Vector3 {
    invoke(0x9226B32EC3F94787, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_GRAPPLE_STATE` — Native ID `0x68E5597FDCEE0EA2` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedGrappleState`
/// - C++ signature: `int GET_PED_GRAPPLE_STATE(Entity p0)`
#[doc(alias = "GET_PED_GRAPPLE_STATE")]
#[doc(alias = "GetPedGrappleState")]
#[inline]
pub fn get_ped_grapple_state(p0: Entity) -> i32 {
    invoke(0x68E5597FDCEE0EA2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_GROUP_INDEX` — Native ID `0x4B18598A0E9D1ECC` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedGroupIndex`
/// - C++ signature: `Entity GET_PED_GROUP_INDEX(Entity p0)`
#[doc(alias = "GET_PED_GROUP_INDEX")]
#[doc(alias = "GetPedGroupIndex")]
#[inline]
pub fn get_ped_group_index(p0: Entity) -> Entity {
    invoke(0x4B18598A0E9D1ECC, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_IS_BEING_GRAPPLED` — Native ID `0x4A74FBEAC42030DA` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedIsBeingGrappled`
/// - C++ signature: `BOOL GET_PED_IS_BEING_GRAPPLED(Entity p0)`
#[doc(alias = "GET_PED_IS_BEING_GRAPPLED")]
#[doc(alias = "GetPedIsBeingGrappled")]
#[inline]
pub fn get_ped_is_being_grappled(p0: Entity) -> bool {
    invoke(0x4A74FBEAC42030DA, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_IS_DOING_COMBAT_ROLL` — Native ID `0x1106790C0F3A8B35` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetPedIsDoingCombatRoll`
/// - C++ signature: `BOOL GET_PED_IS_DOING_COMBAT_ROLL(Entity p0)`
#[doc(alias = "GET_PED_IS_DOING_COMBAT_ROLL")]
#[doc(alias = "GetPedIsDoingCombatRoll")]
#[inline]
pub fn get_ped_is_doing_combat_roll(p0: Entity) -> bool {
    invoke(0x1106790C0F3A8B35, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_IS_GRAPPLING` — Native ID `0xEE449C98F1661C40` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedIsGrappling`
/// - C++ signature: `BOOL GET_PED_IS_GRAPPLING(Entity p0)`
#[doc(alias = "GET_PED_IS_GRAPPLING")]
#[doc(alias = "GetPedIsGrappling")]
#[inline]
pub fn get_ped_is_grappling(p0: Entity) -> bool {
    invoke(0xEE449C98F1661C40, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_LAST_DAMAGE_BONE` — Native ID `0x42615B6328A69F09` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedLastDamageBone`
/// - C++ signature: `BOOL GET_PED_LAST_DAMAGE_BONE(Entity p0, Any p1)`
#[doc(alias = "GET_PED_LAST_DAMAGE_BONE")]
#[doc(alias = "GetPedLastDamageBone")]
#[inline]
pub fn get_ped_last_damage_bone(p0: Entity, p1: Any) -> bool {
    invoke(0x42615B6328A69F09, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_MAX_HEALTH` — Native ID `0x17CDB10CB8FF5BE9` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedMaxHealth`
/// - C++ signature: `int GET_PED_MAX_HEALTH(Entity p0)`
#[doc(alias = "GET_PED_MAX_HEALTH")]
#[doc(alias = "GetPedMaxHealth")]
#[inline]
pub fn get_ped_max_health(p0: Entity) -> i32 {
    invoke(0x17CDB10CB8FF5BE9, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_MONEY` — Native ID `0x45784518C096EBA4` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedMoney`
/// - C++ signature: `Hash GET_PED_MONEY(Entity p0)`
#[doc(alias = "GET_PED_MONEY")]
#[doc(alias = "GetPedMoney")]
#[inline]
pub fn get_ped_money(p0: Entity) -> Hash {
    invoke(0x45784518C096EBA4, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_NEARBY_PEDS` — Native ID `0x8173B594DC070A03` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedNearbyPeds`
/// - C++ signature: `void GET_PED_NEARBY_PEDS(Entity p0, Any p1, int p2)`
#[doc(alias = "GET_PED_NEARBY_PEDS")]
#[doc(alias = "GetPedNearbyPeds")]
#[inline]
pub fn get_ped_nearby_peds(p0: Entity, p1: Any, p2: i32) {
    invoke(0x8173B594DC070A03, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::GET_PED_NEARBY_VEHICLES` — Native ID `0x05DEF27D30079634` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedNearbyVehicles`
/// - C++ signature: `void GET_PED_NEARBY_VEHICLES(Entity p0, Any p1)`
#[doc(alias = "GET_PED_NEARBY_VEHICLES")]
#[doc(alias = "GetPedNearbyVehicles")]
#[inline]
pub fn get_ped_nearby_vehicles(p0: Entity, p1: Any) {
    invoke(0x05DEF27D30079634, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_PED_PARACHUTE_STATE` — Native ID `0x833686498630267D` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedParachuteState`
/// - C++ signature: `int GET_PED_PARACHUTE_STATE(Entity p0)`
#[doc(alias = "GET_PED_PARACHUTE_STATE")]
#[doc(alias = "GetPedParachuteState")]
#[inline]
pub fn get_ped_parachute_state(p0: Entity) -> i32 {
    invoke(0x833686498630267D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH` — Native ID `0xE84E1C71BD022F0F` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedRelationshipGroupDefaultHash`
/// - C++ signature: `Hash GET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH(Entity p0)`
#[doc(alias = "GET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH")]
#[doc(alias = "GetPedRelationshipGroupDefaultHash")]
#[inline]
pub fn get_ped_relationship_group_default_hash(p0: Entity) -> Hash {
    invoke(0xE84E1C71BD022F0F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_RELATIONSHIP_GROUP_HASH` — Native ID `0x9D26A0FB82422FB7` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedRelationshipGroupHash`
/// - C++ signature: `Hash GET_PED_RELATIONSHIP_GROUP_HASH(Entity p0)`
#[doc(alias = "GET_PED_RELATIONSHIP_GROUP_HASH")]
#[doc(alias = "GetPedRelationshipGroupHash")]
#[inline]
pub fn get_ped_relationship_group_hash(p0: Entity) -> Hash {
    invoke(0x9D26A0FB82422FB7, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_SOURCE_OF_DEATH` — Native ID `0x147B8D736C3749B2` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedSourceOfDeath`
/// - C++ signature: `Entity GET_PED_SOURCE_OF_DEATH(Entity p0)`
#[doc(alias = "GET_PED_SOURCE_OF_DEATH")]
#[doc(alias = "GetPedSourceOfDeath")]
#[inline]
pub fn get_ped_source_of_death(p0: Entity) -> Entity {
    invoke(0x147B8D736C3749B2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_TIME_OF_DEATH` — Native ID `0xCEE51675E1677E84` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedTimeOfDeath`
/// - C++ signature: `Hash GET_PED_TIME_OF_DEATH(Entity p0)`
#[doc(alias = "GET_PED_TIME_OF_DEATH")]
#[doc(alias = "GetPedTimeOfDeath")]
#[inline]
pub fn get_ped_time_of_death(p0: Entity) -> Hash {
    invoke(0xCEE51675E1677E84, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER` — Native ID `0x6FC6758E4241EB7C` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetPedToPlayerWeaponDamageModifier`
/// - C++ signature: `float GET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER(Entity p0)`
#[doc(alias = "GET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER")]
#[doc(alias = "GetPedToPlayerWeaponDamageModifier")]
#[inline]
pub fn get_ped_to_player_weapon_damage_modifier(p0: Entity) -> f32 {
    invoke(0x6FC6758E4241EB7C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER_F51D` — Native ID `0xF51D11EB6C918352` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `GetPedToPlayerWeaponDamageModifierF51d`
/// - C++ signature: `float GET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER_F51D(Entity p0)`
#[doc(alias = "GET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER_F51D")]
#[doc(alias = "GetPedToPlayerWeaponDamageModifierF51d")]
#[inline]
pub fn get_ped_to_player_weapon_damage_modifier_f51d(p0: Entity) -> f32 {
    invoke(0xF51D11EB6C918352, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_RELATIONSHIP_BETWEEN_PEDS` — Native ID `0xF1508EDE145A52C5` (`corroborated`).
///
/// - FiveM Lua alias: `GetRelationshipBetweenPeds`
/// - C++ signature: `Hash GET_RELATIONSHIP_BETWEEN_PEDS(Entity p0, Entity p1)`
#[doc(alias = "GET_RELATIONSHIP_BETWEEN_PEDS")]
#[doc(alias = "GetRelationshipBetweenPeds")]
#[inline]
pub fn get_relationship_between_peds(p0: Entity, p1: Entity) -> Hash {
    invoke(0xF1508EDE145A52C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_SEAT_PED_IS_TRYING_TO_ENTER` — Native ID `0x29BE432D90B37A53` (`corroborated`).
///
/// - FiveM Lua alias: `GetSeatPedIsTryingToEnter`
/// - C++ signature: `int GET_SEAT_PED_IS_TRYING_TO_ENTER(Entity p0)`
#[doc(alias = "GET_SEAT_PED_IS_TRYING_TO_ENTER")]
#[doc(alias = "GetSeatPedIsTryingToEnter")]
#[inline]
pub fn get_seat_ped_is_trying_to_enter(p0: Entity) -> i32 {
    invoke(0x29BE432D90B37A53, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_SEAT_PED_IS_USING` — Native ID `0xDDD5FF1AB18934A8` (`corroborated`).
///
/// - FiveM Lua alias: `GetSeatPedIsUsing`
/// - C++ signature: `int GET_SEAT_PED_IS_USING(Entity p0)`
#[doc(alias = "GET_SEAT_PED_IS_USING")]
#[doc(alias = "GetSeatPedIsUsing")]
#[inline]
pub fn get_seat_ped_is_using(p0: Entity) -> i32 {
    invoke(0xDDD5FF1AB18934A8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::GET_VEHICLE_PED_IS_ENTERING` — Native ID `0x27C85A0306D96E51` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehiclePedIsEntering`
/// - C++ signature: `Entity GET_VEHICLE_PED_IS_ENTERING(Entity p0, BOOL p1)`
#[doc(alias = "GET_VEHICLE_PED_IS_ENTERING")]
#[doc(alias = "GetVehiclePedIsEntering")]
#[inline]
pub fn get_vehicle_ped_is_entering(p0: Entity, p1: bool) -> Entity {
    invoke(0x27C85A0306D96E51, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::GET_VEHICLE_PED_IS_USING` — Native ID `0xE5D157829F6B52FE` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehiclePedIsUsing`
/// - C++ signature: `Entity GET_VEHICLE_PED_IS_USING(Entity p0, BOOL p1)`
#[doc(alias = "GET_VEHICLE_PED_IS_USING")]
#[doc(alias = "GetVehiclePedIsUsing")]
#[inline]
pub fn get_vehicle_ped_is_using(p0: Entity, p1: bool) -> Entity {
    invoke(0xE5D157829F6B52FE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::HAS_MOTION_TYPE_ASSET_LOADED` — Native ID `0x5E332FCB7AB4364E` (`corroborated`).
///
/// - FiveM Lua alias: `HasMotionTypeAssetLoaded`
/// - C++ signature: `BOOL HAS_MOTION_TYPE_ASSET_LOADED(Hash p0, Entity p1)`
#[doc(alias = "HAS_MOTION_TYPE_ASSET_LOADED")]
#[doc(alias = "HasMotionTypeAssetLoaded")]
#[inline]
pub fn has_motion_type_asset_loaded(p0: Hash, p1: Entity) -> bool {
    invoke(0x5E332FCB7AB4364E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::INSTANTLY_FILL_PED_POPULATION` — Native ID `0xF06B837EB8A6338C` (`corroborated`).
///
/// - FiveM Lua alias: `InstantlyFillPedPopulation`
/// - C++ signature: `void INSTANTLY_FILL_PED_POPULATION()`
#[doc(alias = "INSTANTLY_FILL_PED_POPULATION")]
#[doc(alias = "InstantlyFillPedPopulation")]
#[inline]
pub fn instantly_fill_ped_population() {
    invoke(0xF06B837EB8A6338C, |_| {})
}

/// `PED::IS_ANY_HOSTILE_PED_NEAR_POINT` — Native ID `0x4DAD90609788D24D` (`corroborated`).
///
/// - FiveM Lua alias: `IsAnyHostilePedNearPoint`
/// - C++ signature: `BOOL IS_ANY_HOSTILE_PED_NEAR_POINT(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "IS_ANY_HOSTILE_PED_NEAR_POINT")]
#[doc(alias = "IsAnyHostilePedNearPoint")]
#[inline]
pub fn is_any_hostile_ped_near_point(p0: Entity, p1: Vector3, p2: f32) -> bool {
    invoke(0x4DAD90609788D24D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::IS_CONVERSATION_PED_DEAD` — Native ID `0x97604F3347D5F23A` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsConversationPedDead`
/// - C++ signature: `BOOL IS_CONVERSATION_PED_DEAD(Entity p0)`
#[doc(alias = "IS_CONVERSATION_PED_DEAD")]
#[doc(alias = "IsConversationPedDead")]
#[inline]
pub fn is_conversation_ped_dead(p0: Entity) -> bool {
    invoke(0x97604F3347D5F23A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_INSTANTLY_FILL_PED_POPULATION_FINISHED` — Native ID `0x01333AB0F11C0F28` (`corroborated`).
///
/// - FiveM Lua alias: `IsInstantlyFillPedPopulationFinished`
/// - C++ signature: `BOOL IS_INSTANTLY_FILL_PED_POPULATION_FINISHED()`
#[doc(alias = "IS_INSTANTLY_FILL_PED_POPULATION_FINISHED")]
#[doc(alias = "IsInstantlyFillPedPopulationFinished")]
#[inline]
pub fn is_instantly_fill_ped_population_finished() -> bool {
    invoke(0x01333AB0F11C0F28, |_| {})
}

/// `PED::IS_PED_AIMING_FROM_COVER` — Native ID `0x95CCFF1AC6674ED8` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedAimingFromCover`
/// - C++ signature: `int IS_PED_AIMING_FROM_COVER(Entity p0)`
#[doc(alias = "IS_PED_AIMING_FROM_COVER")]
#[doc(alias = "IsPedAimingFromCover")]
#[inline]
pub fn is_ped_aiming_from_cover(p0: Entity) -> i32 {
    invoke(0x95CCFF1AC6674ED8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_A_PLAYER` — Native ID `0x73934974EDACB3CB` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedAPlayer`
/// - C++ signature: `BOOL IS_PED_A_PLAYER(Entity p0)`
#[doc(alias = "IS_PED_A_PLAYER")]
#[doc(alias = "IsPedAPlayer")]
#[inline]
pub fn is_ped_a_player(p0: Entity) -> bool {
    invoke(0x73934974EDACB3CB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_BEING_JACKED` — Native ID `0x20E676EC65B6801D` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedBeingJacked`
/// - C++ signature: `BOOL IS_PED_BEING_JACKED(Entity p0)`
#[doc(alias = "IS_PED_BEING_JACKED")]
#[doc(alias = "IsPedBeingJacked")]
#[inline]
pub fn is_ped_being_jacked(p0: Entity) -> bool {
    invoke(0x20E676EC65B6801D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_BEING_STEALTH_KILLED` — Native ID `0x2163A20D79C4DC10` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedBeingStealthKilled`
/// - C++ signature: `BOOL IS_PED_BEING_STEALTH_KILLED(Entity p0)`
#[doc(alias = "IS_PED_BEING_STEALTH_KILLED")]
#[doc(alias = "IsPedBeingStealthKilled")]
#[inline]
pub fn is_ped_being_stealth_killed(p0: Entity) -> bool {
    invoke(0x2163A20D79C4DC10, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_BEING_STUNNED` — Native ID `0x4BEC7117B045331C` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedBeingStunned`
/// - C++ signature: `BOOL IS_PED_BEING_STUNNED(Entity p0, int p1)`
#[doc(alias = "IS_PED_BEING_STUNNED")]
#[doc(alias = "IsPedBeingStunned")]
#[inline]
pub fn is_ped_being_stunned(p0: Entity, p1: i32) -> bool {
    invoke(0x4BEC7117B045331C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_CARRYING_SOMETHING` — Native ID `0x77EB5C9408E69D2F` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsPedCarryingSomething`
/// - C++ signature: `BOOL IS_PED_CARRYING_SOMETHING(Entity p0, Hash p1)`
#[doc(alias = "IS_PED_CARRYING_SOMETHING")]
#[doc(alias = "IsPedCarryingSomething")]
#[inline]
pub fn is_ped_carrying_something(p0: Entity, p1: Hash) -> bool {
    invoke(0x77EB5C9408E69D2F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_CLIMBING` — Native ID `0xB74019DCAC1734B0` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedClimbing`
/// - C++ signature: `BOOL IS_PED_CLIMBING(Entity p0)`
#[doc(alias = "IS_PED_CLIMBING")]
#[doc(alias = "IsPedClimbing")]
#[inline]
pub fn is_ped_climbing(p0: Entity) -> bool {
    invoke(0xB74019DCAC1734B0, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_DEAD_OR_DYING` — Native ID `0x7736AFC7CCE82124` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedDeadOrDying`
/// - C++ signature: `BOOL IS_PED_DEAD_OR_DYING(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_DEAD_OR_DYING")]
#[doc(alias = "IsPedDeadOrDying")]
#[inline]
pub fn is_ped_dead_or_dying(p0: Entity, p1: bool) -> bool {
    invoke(0x7736AFC7CCE82124, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_DEFENSIVE_AREA_ACTIVE` — Native ID `0xBABEDDB8459C2601` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedDefensiveAreaActive`
/// - C++ signature: `BOOL IS_PED_DEFENSIVE_AREA_ACTIVE(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_DEFENSIVE_AREA_ACTIVE")]
#[doc(alias = "IsPedDefensiveAreaActive")]
#[inline]
pub fn is_ped_defensive_area_active(p0: Entity, p1: bool) -> bool {
    invoke(0xBABEDDB8459C2601, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_DIVING` — Native ID `0x901064EEAAD847DB` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedDiving`
/// - C++ signature: `BOOL IS_PED_DIVING(Entity p0)`
#[doc(alias = "IS_PED_DIVING")]
#[doc(alias = "IsPedDiving")]
#[inline]
pub fn is_ped_diving(p0: Entity) -> bool {
    invoke(0x901064EEAAD847DB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_DOING_DRIVEBY` — Native ID `0xE4070D404D3F7933` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedDoingDriveby`
/// - C++ signature: `BOOL IS_PED_DOING_DRIVEBY(Entity p0)`
#[doc(alias = "IS_PED_DOING_DRIVEBY")]
#[doc(alias = "IsPedDoingDriveby")]
#[inline]
pub fn is_ped_doing_driveby(p0: Entity) -> bool {
    invoke(0xE4070D404D3F7933, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_DUCKING` — Native ID `0x4A3A181499F79EF6` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsPedDucking`
/// - C++ signature: `BOOL IS_PED_DUCKING(Entity p0)`
#[doc(alias = "IS_PED_DUCKING")]
#[doc(alias = "IsPedDucking")]
#[inline]
pub fn is_ped_ducking(p0: Entity) -> bool {
    invoke(0x4A3A181499F79EF6, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_ENTERING_ANY_TRANSPORT` — Native ID `0x06D92CB2E2B94BE8` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedEnteringAnyTransport`
/// - C++ signature: `BOOL IS_PED_ENTERING_ANY_TRANSPORT(Entity p0)`
#[doc(alias = "IS_PED_ENTERING_ANY_TRANSPORT")]
#[doc(alias = "IsPedEnteringAnyTransport")]
#[inline]
pub fn is_ped_entering_any_transport(p0: Entity) -> bool {
    invoke(0x06D92CB2E2B94BE8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_EVASIVE_DIVING` — Native ID `0x91EFA767BEB9BE3D` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedEvasiveDiving`
/// - C++ signature: `BOOL IS_PED_EVASIVE_DIVING(Entity p0, Any p1)`
#[doc(alias = "IS_PED_EVASIVE_DIVING")]
#[doc(alias = "IsPedEvasiveDiving")]
#[inline]
pub fn is_ped_evasive_diving(p0: Entity, p1: Any) -> bool {
    invoke(0x91EFA767BEB9BE3D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_FACING_PED` — Native ID `0xF5ABA55C28E9B624` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedFacingPed`
/// - C++ signature: `BOOL IS_PED_FACING_PED(Entity p0, Entity p1, float p2)`
#[doc(alias = "IS_PED_FACING_PED")]
#[doc(alias = "IsPedFacingPed")]
#[inline]
pub fn is_ped_facing_ped(p0: Entity, p1: Entity, p2: f32) -> bool {
    invoke(0xF5ABA55C28E9B624, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::IS_PED_FALLING` — Native ID `0x0E3B205C046D5EFD` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedFalling`
/// - C++ signature: `BOOL IS_PED_FALLING(Entity p0)`
#[doc(alias = "IS_PED_FALLING")]
#[doc(alias = "IsPedFalling")]
#[inline]
pub fn is_ped_falling(p0: Entity) -> bool {
    invoke(0x0E3B205C046D5EFD, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_FALLING_OVER` — Native ID `0x79213F09C1A6D2FB` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedFallingOver`
/// - C++ signature: `BOOL IS_PED_FALLING_OVER(Entity p0)`
#[doc(alias = "IS_PED_FALLING_OVER")]
#[doc(alias = "IsPedFallingOver")]
#[inline]
pub fn is_ped_falling_over(p0: Entity) -> bool {
    invoke(0x79213F09C1A6D2FB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_FATALLY_INJURED` — Native ID `0xA912A57F27C6BAF8` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedFatallyInjured`
/// - C++ signature: `BOOL IS_PED_FATALLY_INJURED(Entity p0)`
#[doc(alias = "IS_PED_FATALLY_INJURED")]
#[doc(alias = "IsPedFatallyInjured")]
#[inline]
pub fn is_ped_fatally_injured(p0: Entity) -> bool {
    invoke(0xA912A57F27C6BAF8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_FLEEING` — Native ID `0xC7E07B7D44331FF4` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedFleeing`
/// - C++ signature: `BOOL IS_PED_FLEEING(Entity p0)`
#[doc(alias = "IS_PED_FLEEING")]
#[doc(alias = "IsPedFleeing")]
#[inline]
pub fn is_ped_fleeing(p0: Entity) -> bool {
    invoke(0xC7E07B7D44331FF4, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_GETTING_INTO_A_VEHICLE` — Native ID `0xA8DDB87144F9D4D4` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedGettingIntoAVehicle`
/// - C++ signature: `BOOL IS_PED_GETTING_INTO_A_VEHICLE(Entity p0)`
#[doc(alias = "IS_PED_GETTING_INTO_A_VEHICLE")]
#[doc(alias = "IsPedGettingIntoAVehicle")]
#[inline]
pub fn is_ped_getting_into_a_vehicle(p0: Entity) -> bool {
    invoke(0xA8DDB87144F9D4D4, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_GOING_INTO_COVER` — Native ID `0xC81A652A609A243A` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedGoingIntoCover`
/// - C++ signature: `int IS_PED_GOING_INTO_COVER(Entity p0)`
#[doc(alias = "IS_PED_GOING_INTO_COVER")]
#[doc(alias = "IsPedGoingIntoCover")]
#[inline]
pub fn is_ped_going_into_cover(p0: Entity) -> i32 {
    invoke(0xC81A652A609A243A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_GROUP_LEADER` — Native ID `0xF3E3D5CA78749769` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedGroupLeader`
/// - C++ signature: `BOOL IS_PED_GROUP_LEADER(Entity p0, Entity p1)`
#[doc(alias = "IS_PED_GROUP_LEADER")]
#[doc(alias = "IsPedGroupLeader")]
#[inline]
pub fn is_ped_group_leader(p0: Entity, p1: Entity) -> bool {
    invoke(0xF3E3D5CA78749769, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_GROUP_MEMBER` — Native ID `0xCB98EE6E644FE1C7` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedGroupMember`
/// - C++ signature: `BOOL IS_PED_GROUP_MEMBER(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "IS_PED_GROUP_MEMBER")]
#[doc(alias = "IsPedGroupMember")]
#[inline]
pub fn is_ped_group_member(p0: Entity, p1: Entity, p2: bool) -> bool {
    invoke(0xCB98EE6E644FE1C7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::IS_PED_HEADING_TOWARDS_POSITION` — Native ID `0x8346923F030C85BA` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedHeadingTowardsPosition`
/// - C++ signature: `BOOL IS_PED_HEADING_TOWARDS_POSITION(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "IS_PED_HEADING_TOWARDS_POSITION")]
#[doc(alias = "IsPedHeadingTowardsPosition")]
#[inline]
pub fn is_ped_heading_towards_position(p0: Entity, p1: Vector3, p2: f32) -> bool {
    invoke(0x8346923F030C85BA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::IS_PED_HELMET_VISOR_UP` — Native ID `0x9E8C9020C250ADBF` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsPedHelmetVisorUp`
/// - C++ signature: `BOOL IS_PED_HELMET_VISOR_UP(Entity p0)`
#[doc(alias = "IS_PED_HELMET_VISOR_UP")]
#[doc(alias = "IsPedHelmetVisorUp")]
#[inline]
pub fn is_ped_helmet_visor_up(p0: Entity) -> bool {
    invoke(0x9E8C9020C250ADBF, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_HUMAN` — Native ID `0x566D8862467FF9E2` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedHuman`
/// - C++ signature: `BOOL IS_PED_HUMAN(Entity p0)`
#[doc(alias = "IS_PED_HUMAN")]
#[doc(alias = "IsPedHuman")]
#[inline]
pub fn is_ped_human(p0: Entity) -> bool {
    invoke(0x566D8862467FF9E2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_INVESTIGATING` — Native ID `0xADB747C08A7C562C` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInvestigating`
/// - C++ signature: `BOOL IS_PED_INVESTIGATING(Entity p0)`
#[doc(alias = "IS_PED_INVESTIGATING")]
#[doc(alias = "IsPedInvestigating")]
#[inline]
pub fn is_ped_investigating(p0: Entity) -> bool {
    invoke(0xADB747C08A7C562C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_IN_ANY_VEHICLE` — Native ID `0xE2DA35F466854298` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInAnyVehicle`
/// - C++ signature: `BOOL IS_PED_IN_ANY_VEHICLE(Entity p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "IS_PED_IN_ANY_VEHICLE")]
#[doc(alias = "IsPedInAnyVehicle")]
#[inline]
pub fn is_ped_in_any_vehicle(p0: Entity, p1: bool, p2: bool, p3: bool) -> bool {
    invoke(0xE2DA35F466854298, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::IS_PED_IN_COMBAT` — Native ID `0x9959D871B7A60E03` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInCombat`
/// - C++ signature: `BOOL IS_PED_IN_COMBAT(Entity p0, Entity p1)`
#[doc(alias = "IS_PED_IN_COMBAT")]
#[doc(alias = "IsPedInCombat")]
#[inline]
pub fn is_ped_in_combat(p0: Entity, p1: Entity) -> bool {
    invoke(0x9959D871B7A60E03, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_IN_GROUP` — Native ID `0x2B53008BA76E353A` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInGroup`
/// - C++ signature: `BOOL IS_PED_IN_GROUP(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_IN_GROUP")]
#[doc(alias = "IsPedInGroup")]
#[inline]
pub fn is_ped_in_group(p0: Entity, p1: bool) -> bool {
    invoke(0x2B53008BA76E353A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_IN_MELEE_COMBAT` — Native ID `0xE152AEA6B1DF64D3` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInMeleeCombat`
/// - C++ signature: `BOOL IS_PED_IN_MELEE_COMBAT(Entity p0)`
#[doc(alias = "IS_PED_IN_MELEE_COMBAT")]
#[doc(alias = "IsPedInMeleeCombat")]
#[inline]
pub fn is_ped_in_melee_combat(p0: Entity) -> bool {
    invoke(0xE152AEA6B1DF64D3, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_IN_PARACHUTE_FREE_FALL` — Native ID `0xF0E3EDFF82317425` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInParachuteFreeFall`
/// - C++ signature: `BOOL IS_PED_IN_PARACHUTE_FREE_FALL(Entity p0)`
#[doc(alias = "IS_PED_IN_PARACHUTE_FREE_FALL")]
#[doc(alias = "IsPedInParachuteFreeFall")]
#[inline]
pub fn is_ped_in_parachute_free_fall(p0: Entity) -> bool {
    invoke(0xF0E3EDFF82317425, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_IN_VEHICLE` — Native ID `0xD86446245C11B5F8` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInVehicle`
/// - C++ signature: `BOOL IS_PED_IN_VEHICLE(Entity p0, Entity p1, BOOL p2, BOOL p3, BOOL p4)`
#[doc(alias = "IS_PED_IN_VEHICLE")]
#[doc(alias = "IsPedInVehicle")]
#[inline]
pub fn is_ped_in_vehicle(p0: Entity, p1: Entity, p2: bool, p3: bool, p4: bool) -> bool {
    invoke(0xD86446245C11B5F8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::IS_PED_JACKING` — Native ID `0xE2049E25B51B006E` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedJacking`
/// - C++ signature: `BOOL IS_PED_JACKING(Entity p0)`
#[doc(alias = "IS_PED_JACKING")]
#[doc(alias = "IsPedJacking")]
#[inline]
pub fn is_ped_jacking(p0: Entity) -> bool {
    invoke(0xE2049E25B51B006E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_JUMPING` — Native ID `0xFF5F4068312543A6` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedJumping`
/// - C++ signature: `BOOL IS_PED_JUMPING(Entity p0)`
#[doc(alias = "IS_PED_JUMPING")]
#[doc(alias = "IsPedJumping")]
#[inline]
pub fn is_ped_jumping(p0: Entity) -> bool {
    invoke(0xFF5F4068312543A6, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_JUMPING_OUT_OF_VEHICLE` — Native ID `0xDFBB49C9BCC22001` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedJumpingOutOfVehicle`
/// - C++ signature: `BOOL IS_PED_JUMPING_OUT_OF_VEHICLE(Entity p0)`
#[doc(alias = "IS_PED_JUMPING_OUT_OF_VEHICLE")]
#[doc(alias = "IsPedJumpingOutOfVehicle")]
#[inline]
pub fn is_ped_jumping_out_of_vehicle(p0: Entity) -> bool {
    invoke(0xDFBB49C9BCC22001, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_MALE` — Native ID `0x8B7745B99260A055` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedMale`
/// - C++ signature: `BOOL IS_PED_MALE(Entity p0)`
#[doc(alias = "IS_PED_MALE")]
#[doc(alias = "IsPedMale")]
#[inline]
pub fn is_ped_male(p0: Entity) -> bool {
    invoke(0x8B7745B99260A055, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_MODEL` — Native ID `0xCA75A408362AA4E5` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedModel`
/// - C++ signature: `BOOL IS_PED_MODEL(Entity p0, Hash p1)`
#[doc(alias = "IS_PED_MODEL")]
#[doc(alias = "IsPedModel")]
#[inline]
pub fn is_ped_model(p0: Entity, p1: Hash) -> bool {
    invoke(0xCA75A408362AA4E5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_ON_ANY_BIKE` — Native ID `0x94C74948338D2A83` (`inferred-high`).
///
/// - FiveM Lua alias: `IsPedOnAnyBike`
/// - C++ signature: `BOOL IS_PED_ON_ANY_BIKE(Entity p0)`
#[doc(alias = "IS_PED_ON_ANY_BIKE")]
#[doc(alias = "IsPedOnAnyBike")]
#[inline]
pub fn is_ped_on_any_bike(p0: Entity) -> bool {
    invoke(0x94C74948338D2A83, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_ON_FOOT` — Native ID `0x4C80A64DFE011982` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedOnFoot`
/// - C++ signature: `BOOL IS_PED_ON_FOOT(Entity p0)`
#[doc(alias = "IS_PED_ON_FOOT")]
#[doc(alias = "IsPedOnFoot")]
#[inline]
pub fn is_ped_on_foot(p0: Entity) -> bool {
    invoke(0x4C80A64DFE011982, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_ON_SPECIFIC_VEHICLE` — Native ID `0xA650C44D13A0991B` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsPedOnSpecificVehicle`
/// - C++ signature: `BOOL IS_PED_ON_SPECIFIC_VEHICLE(Entity p0, Entity p1)`
#[doc(alias = "IS_PED_ON_SPECIFIC_VEHICLE")]
#[doc(alias = "IsPedOnSpecificVehicle")]
#[inline]
pub fn is_ped_on_specific_vehicle(p0: Entity, p1: Entity) -> bool {
    invoke(0xA650C44D13A0991B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_ON_VEHICLE` — Native ID `0x8671A054988DD514` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsPedOnVehicle`
/// - C++ signature: `BOOL IS_PED_ON_VEHICLE(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_ON_VEHICLE")]
#[doc(alias = "IsPedOnVehicle")]
#[inline]
pub fn is_ped_on_vehicle(p0: Entity, p1: bool) -> bool {
    invoke(0x8671A054988DD514, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_PERFORMING_MELEE_ACTION` — Native ID `0x0667F0282335E6E2` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedPerformingMeleeAction`
/// - C++ signature: `BOOL IS_PED_PERFORMING_MELEE_ACTION(Entity p0, int p1, Hash p2)`
#[doc(alias = "IS_PED_PERFORMING_MELEE_ACTION")]
#[doc(alias = "IsPedPerformingMeleeAction")]
#[inline]
pub fn is_ped_performing_melee_action(p0: Entity, p1: i32, p2: Hash) -> bool {
    invoke(0x0667F0282335E6E2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::IS_PED_RAGDOLL` — Native ID `0xA7E3A4AAB81B1688` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedRagdoll`
/// - C++ signature: `BOOL IS_PED_RAGDOLL(Entity p0)`
#[doc(alias = "IS_PED_RAGDOLL")]
#[doc(alias = "IsPedRagdoll")]
#[inline]
pub fn is_ped_ragdoll(p0: Entity) -> bool {
    invoke(0xA7E3A4AAB81B1688, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_READY_TO_RENDER` — Native ID `0x273014C35F437051` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedReadyToRender`
/// - C++ signature: `BOOL IS_PED_READY_TO_RENDER(Entity p0)`
#[doc(alias = "IS_PED_READY_TO_RENDER")]
#[doc(alias = "IsPedReadyToRender")]
#[inline]
pub fn is_ped_ready_to_render(p0: Entity) -> bool {
    invoke(0x273014C35F437051, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_RELOADING` — Native ID `0x739BA6AEDB4EFF39` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedReloading`
/// - C++ signature: `BOOL IS_PED_RELOADING(Entity p0)`
#[doc(alias = "IS_PED_RELOADING")]
#[doc(alias = "IsPedReloading")]
#[inline]
pub fn is_ped_reloading(p0: Entity) -> bool {
    invoke(0x739BA6AEDB4EFF39, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_RESPONDING_TO_EVENT` — Native ID `0x8A378F979DA488B2` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedRespondingToEvent`
/// - C++ signature: `BOOL IS_PED_RESPONDING_TO_EVENT(Entity p0, Hash p1)`
#[doc(alias = "IS_PED_RESPONDING_TO_EVENT")]
#[doc(alias = "IsPedRespondingToEvent")]
#[inline]
pub fn is_ped_responding_to_event(p0: Entity, p1: Hash) -> bool {
    invoke(0x8A378F979DA488B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_RESPONDING_TO_THREAT` — Native ID `0xBCC0D32988ADA440` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedRespondingToThreat`
/// - C++ signature: `BOOL IS_PED_RESPONDING_TO_THREAT(Entity p0)`
#[doc(alias = "IS_PED_RESPONDING_TO_THREAT")]
#[doc(alias = "IsPedRespondingToThreat")]
#[inline]
pub fn is_ped_responding_to_threat(p0: Entity) -> bool {
    invoke(0xBCC0D32988ADA440, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_RUNNING_MELEE_TASK` — Native ID `0x72CA8A3B6BECD283` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsPedRunningMeleeTask`
/// - C++ signature: `BOOL IS_PED_RUNNING_MELEE_TASK(Entity p0)`
#[doc(alias = "IS_PED_RUNNING_MELEE_TASK")]
#[doc(alias = "IsPedRunningMeleeTask")]
#[inline]
pub fn is_ped_running_melee_task(p0: Entity) -> bool {
    invoke(0x72CA8A3B6BECD283, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_RUNNING_MOBILE_PHONE_TASK` — Native ID `0x7D0DA88AD501AD08` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedRunningMobilePhoneTask`
/// - C++ signature: `BOOL IS_PED_RUNNING_MOBILE_PHONE_TASK(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_RUNNING_MOBILE_PHONE_TASK")]
#[doc(alias = "IsPedRunningMobilePhoneTask")]
#[inline]
pub fn is_ped_running_mobile_phone_task(p0: Entity, p1: bool) -> bool {
    invoke(0x7D0DA88AD501AD08, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_SHOOTING` — Native ID `0x32F80E5ECB9E97D7` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedShooting`
/// - C++ signature: `BOOL IS_PED_SHOOTING(Entity p0)`
#[doc(alias = "IS_PED_SHOOTING")]
#[doc(alias = "IsPedShooting")]
#[inline]
pub fn is_ped_shooting(p0: Entity) -> bool {
    invoke(0x32F80E5ECB9E97D7, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_SITTING_IN_ANY_VEHICLE` — Native ID `0x124601077D955A79` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedSittingInAnyVehicle`
/// - C++ signature: `BOOL IS_PED_SITTING_IN_ANY_VEHICLE(Entity p0)`
#[doc(alias = "IS_PED_SITTING_IN_ANY_VEHICLE")]
#[doc(alias = "IsPedSittingInAnyVehicle")]
#[inline]
pub fn is_ped_sitting_in_any_vehicle(p0: Entity) -> bool {
    invoke(0x124601077D955A79, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_SITTING_IN_VEHICLE` — Native ID `0x86DCF03D57F755E2` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedSittingInVehicle`
/// - C++ signature: `BOOL IS_PED_SITTING_IN_VEHICLE(Entity p0, Entity p1)`
#[doc(alias = "IS_PED_SITTING_IN_VEHICLE")]
#[doc(alias = "IsPedSittingInVehicle")]
#[inline]
pub fn is_ped_sitting_in_vehicle(p0: Entity, p1: Entity) -> bool {
    invoke(0x86DCF03D57F755E2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_STOPPED` — Native ID `0x0B475DEBACF6BB09` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedStopped`
/// - C++ signature: `BOOL IS_PED_STOPPED(Entity p0)`
#[doc(alias = "IS_PED_STOPPED")]
#[doc(alias = "IsPedStopped")]
#[inline]
pub fn is_ped_stopped(p0: Entity) -> bool {
    invoke(0x0B475DEBACF6BB09, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_SWIMMING` — Native ID `0xED6A4B3D621CD89C` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedSwimming`
/// - C++ signature: `BOOL IS_PED_SWIMMING(Entity p0)`
#[doc(alias = "IS_PED_SWIMMING")]
#[doc(alias = "IsPedSwimming")]
#[inline]
pub fn is_ped_swimming(p0: Entity) -> bool {
    invoke(0xED6A4B3D621CD89C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_SWIMMING_UNDER_WATER` — Native ID `0xAC66D0CB3FDB7965` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedSwimmingUnderWater`
/// - C++ signature: `BOOL IS_PED_SWIMMING_UNDER_WATER(Entity p0)`
#[doc(alias = "IS_PED_SWIMMING_UNDER_WATER")]
#[doc(alias = "IsPedSwimmingUnderWater")]
#[inline]
pub fn is_ped_swimming_under_water(p0: Entity) -> bool {
    invoke(0xAC66D0CB3FDB7965, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_TRYING_TO_ENTER_A_LOCKED_VEHICLE` — Native ID `0x201A0973BB2D72A2` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedTryingToEnterALockedVehicle`
/// - C++ signature: `BOOL IS_PED_TRYING_TO_ENTER_A_LOCKED_VEHICLE(Entity p0)`
#[doc(alias = "IS_PED_TRYING_TO_ENTER_A_LOCKED_VEHICLE")]
#[doc(alias = "IsPedTryingToEnterALockedVehicle")]
#[inline]
pub fn is_ped_trying_to_enter_a_locked_vehicle(p0: Entity) -> bool {
    invoke(0x201A0973BB2D72A2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_USING_ACTION_MODE` — Native ID `0x2F7A08BAFF18CB97` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedUsingActionMode`
/// - C++ signature: `BOOL IS_PED_USING_ACTION_MODE(Entity p0)`
#[doc(alias = "IS_PED_USING_ACTION_MODE")]
#[doc(alias = "IsPedUsingActionMode")]
#[inline]
pub fn is_ped_using_action_mode(p0: Entity) -> bool {
    invoke(0x2F7A08BAFF18CB97, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::IS_PED_USING_ANY_SCENARIO` — Native ID `0x7F07AEBCA854B5CF` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedUsingAnyScenario`
/// - C++ signature: `BOOL IS_PED_USING_ANY_SCENARIO(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_USING_ANY_SCENARIO")]
#[doc(alias = "IsPedUsingAnyScenario")]
#[inline]
pub fn is_ped_using_any_scenario(p0: Entity, p1: bool) -> bool {
    invoke(0x7F07AEBCA854B5CF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_USING_SCENARIO_HASH` — Native ID `0xA837DD93CB2953EE` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedUsingScenarioHash`
/// - C++ signature: `BOOL IS_PED_USING_SCENARIO_HASH(Entity p0, Hash p1)`
#[doc(alias = "IS_PED_USING_SCENARIO_HASH")]
#[doc(alias = "IsPedUsingScenarioHash")]
#[inline]
pub fn is_ped_using_scenario_hash(p0: Entity, p1: Hash) -> bool {
    invoke(0xA837DD93CB2953EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_USING_THIS_SCENARIO` — Native ID `0x4994306163ABFBE4` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedUsingThisScenario`
/// - C++ signature: `BOOL IS_PED_USING_THIS_SCENARIO(Entity p0, Entity p1)`
#[doc(alias = "IS_PED_USING_THIS_SCENARIO")]
#[doc(alias = "IsPedUsingThisScenario")]
#[inline]
pub fn is_ped_using_this_scenario(p0: Entity, p1: Entity) -> bool {
    invoke(0x4994306163ABFBE4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::IS_PED_VAULTING` — Native ID `0x0A8CF4A1EE838F2E` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedVaulting`
/// - C++ signature: `BOOL IS_PED_VAULTING(Entity p0)`
#[doc(alias = "IS_PED_VAULTING")]
#[doc(alias = "IsPedVaulting")]
#[inline]
pub fn is_ped_vaulting(p0: Entity) -> bool {
    invoke(0x0A8CF4A1EE838F2E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::KNOCK_OFF_PED_PROP` — Native ID `0xC99EA0B790287E95` (`corroborated`).
///
/// - FiveM Lua alias: `KnockOffPedProp`
/// - C++ signature: `void KNOCK_OFF_PED_PROP(Entity p0, BOOL p1, BOOL p2, BOOL p3, BOOL p4)`
#[doc(alias = "KNOCK_OFF_PED_PROP")]
#[doc(alias = "KnockOffPedProp")]
#[inline]
pub fn knock_off_ped_prop(p0: Entity, p1: bool, p2: bool, p3: bool, p4: bool) {
    invoke(0xC99EA0B790287E95, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::KNOCK_PED_OFF_VEHICLE` — Native ID `0x83D657BEBA443458` (`corroborated`).
///
/// - FiveM Lua alias: `KnockPedOffVehicle`
/// - C++ signature: `void KNOCK_PED_OFF_VEHICLE(Entity p0)`
#[doc(alias = "KNOCK_PED_OFF_VEHICLE")]
#[doc(alias = "KnockPedOffVehicle")]
#[inline]
pub fn knock_ped_off_vehicle(p0: Entity) {
    invoke(0x83D657BEBA443458, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::PLAY_FACIAL_ANIM` — Native ID `0x5363FF121E19A357` (`corroborated`).
///
/// - FiveM Lua alias: `PlayFacialAnim`
/// - C++ signature: `void PLAY_FACIAL_ANIM(Entity p0, int p1, int p2)`
#[doc(alias = "PLAY_FACIAL_ANIM")]
#[doc(alias = "PlayFacialAnim")]
#[inline]
pub fn play_facial_anim(p0: Entity, p1: i32, p2: i32) {
    invoke(0x5363FF121E19A357, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::REGISTER_HATED_TARGETS_AROUND_PED` — Native ID `0x407CAB016DDD0CFF` (`corroborated`).
///
/// - FiveM Lua alias: `RegisterHatedTargetsAroundPed`
/// - C++ signature: `void REGISTER_HATED_TARGETS_AROUND_PED(Entity p0, float p1, BOOL p2)`
#[doc(alias = "REGISTER_HATED_TARGETS_AROUND_PED")]
#[doc(alias = "RegisterHatedTargetsAroundPed")]
#[inline]
pub fn register_hated_targets_around_ped(p0: Entity, p1: f32, p2: bool) {
    invoke(0x407CAB016DDD0CFF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::REGISTER_HATED_TARGETS_IN_AREA` — Native ID `0x5C7123A3278C9102` (`corroborated`).
///
/// - FiveM Lua alias: `RegisterHatedTargetsInArea`
/// - C++ signature: `void REGISTER_HATED_TARGETS_IN_AREA(Entity p0, Vector3 p1, float p2, BOOL p3)`
#[doc(alias = "REGISTER_HATED_TARGETS_IN_AREA")]
#[doc(alias = "RegisterHatedTargetsInArea")]
#[inline]
pub fn register_hated_targets_in_area(p0: Entity, p1: Vector3, p2: f32, p3: bool) {
    invoke(0x5C7123A3278C9102, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::REGISTER_TARGET` — Native ID `0x05CB045DD0DA2651` (`corroborated`).
///
/// - FiveM Lua alias: `RegisterTarget`
/// - C++ signature: `void REGISTER_TARGET(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "REGISTER_TARGET")]
#[doc(alias = "RegisterTarget")]
#[inline]
pub fn register_target(p0: Entity, p1: Entity, p2: bool) {
    invoke(0x05CB045DD0DA2651, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::REMOVE_GROUP` — Native ID `0x89508FAC714D096F` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveGroup`
/// - C++ signature: `void REMOVE_GROUP(Entity p0)`
#[doc(alias = "REMOVE_GROUP")]
#[doc(alias = "RemoveGroup")]
#[inline]
pub fn remove_group(p0: Entity) {
    invoke(0x89508FAC714D096F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::REMOVE_PED_DEFENSIVE_AREA` — Native ID `0xEF8BAF568B2B1FD7` (`corroborated`).
///
/// - FiveM Lua alias: `RemovePedDefensiveArea`
/// - C++ signature: `void REMOVE_PED_DEFENSIVE_AREA(Entity p0, BOOL p1)`
#[doc(alias = "REMOVE_PED_DEFENSIVE_AREA")]
#[doc(alias = "RemovePedDefensiveArea")]
#[inline]
pub fn remove_ped_defensive_area(p0: Entity, p1: bool) {
    invoke(0xEF8BAF568B2B1FD7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::REMOVE_PED_FROM_GROUP` — Native ID `0x04EB943D128BFF80` (`corroborated`).
///
/// - FiveM Lua alias: `RemovePedFromGroup`
/// - C++ signature: `void REMOVE_PED_FROM_GROUP(Entity p0)`
#[doc(alias = "REMOVE_PED_FROM_GROUP")]
#[doc(alias = "RemovePedFromGroup")]
#[inline]
pub fn remove_ped_from_group(p0: Entity) {
    invoke(0x04EB943D128BFF80, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::REMOVE_PED_FROM_MOUNT` — Native ID `0x3AE77C56ACC848DE` (`corroborated`).
///
/// - FiveM Lua alias: `RemovePedFromMount`
/// - C++ signature: `void REMOVE_PED_FROM_MOUNT(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "REMOVE_PED_FROM_MOUNT")]
#[doc(alias = "RemovePedFromMount")]
#[inline]
pub fn remove_ped_from_mount(p0: Entity, p1: bool, p2: bool) {
    invoke(0x3AE77C56ACC848DE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::REMOVE_RELATIONSHIP_GROUP` — Native ID `0x54C6C25D4945DBBB` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveRelationshipGroup`
/// - C++ signature: `void REMOVE_RELATIONSHIP_GROUP(Hash p0)`
#[doc(alias = "REMOVE_RELATIONSHIP_GROUP")]
#[doc(alias = "RemoveRelationshipGroup")]
#[inline]
pub fn remove_relationship_group(p0: Hash) {
    invoke(0x54C6C25D4945DBBB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::REMOVE_SCENARIO_BLOCKING_AREA` — Native ID `0x391D6299CE2E948B` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveScenarioBlockingArea`
/// - C++ signature: `void REMOVE_SCENARIO_BLOCKING_AREA(int p0, BOOL p1)`
#[doc(alias = "REMOVE_SCENARIO_BLOCKING_AREA")]
#[doc(alias = "RemoveScenarioBlockingArea")]
#[inline]
pub fn remove_scenario_blocking_area(p0: i32, p1: bool) {
    invoke(0x391D6299CE2E948B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::REMOVE_SCENARIO_BLOCKING_AREAS` — Native ID `0x756D65B62C8BFE28` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveScenarioBlockingAreas`
/// - C++ signature: `void REMOVE_SCENARIO_BLOCKING_AREAS()`
#[doc(alias = "REMOVE_SCENARIO_BLOCKING_AREAS")]
#[doc(alias = "RemoveScenarioBlockingAreas")]
#[inline]
pub fn remove_scenario_blocking_areas() {
    invoke(0x756D65B62C8BFE28, |_| {})
}

/// `PED::RESET_AI_MELEE_WEAPON_DAMAGE_MODIFIER` — Native ID `0x2E29C3C0B91A9583` (`corroborated`).
///
/// - FiveM Lua alias: `ResetAiMeleeWeaponDamageModifier`
/// - C++ signature: `void RESET_AI_MELEE_WEAPON_DAMAGE_MODIFIER()`
#[doc(alias = "RESET_AI_MELEE_WEAPON_DAMAGE_MODIFIER")]
#[doc(alias = "ResetAiMeleeWeaponDamageModifier")]
#[inline]
pub fn reset_ai_melee_weapon_damage_modifier() {
    invoke(0x2E29C3C0B91A9583, |_| {})
}

/// `PED::RESET_AI_WEAPON_DAMAGE_MODIFIER` — Native ID `0xE6FAEF125DAE0161` (`inferred-medium`).
///
/// - FiveM Lua alias: `ResetAiWeaponDamageModifier`
/// - C++ signature: `void RESET_AI_WEAPON_DAMAGE_MODIFIER(Entity p0)`
#[doc(alias = "RESET_AI_WEAPON_DAMAGE_MODIFIER")]
#[doc(alias = "ResetAiWeaponDamageModifier")]
#[inline]
pub fn reset_ai_weapon_damage_modifier(p0: Entity) {
    invoke(0xE6FAEF125DAE0161, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::RESET_PED_LAST_VEHICLE` — Native ID `0x9572274444721730` (`corroborated`).
///
/// - FiveM Lua alias: `ResetPedLastVehicle`
/// - C++ signature: `void RESET_PED_LAST_VEHICLE(Entity p0)`
#[doc(alias = "RESET_PED_LAST_VEHICLE")]
#[doc(alias = "ResetPedLastVehicle")]
#[inline]
pub fn reset_ped_last_vehicle(p0: Entity) {
    invoke(0x9572274444721730, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::RESURRECT_PED` — Native ID `0x74639FCA8E43717C` (`corroborated`).
///
/// - FiveM Lua alias: `ResurrectPed`
/// - C++ signature: `void RESURRECT_PED(Entity p0)`
#[doc(alias = "RESURRECT_PED")]
#[doc(alias = "ResurrectPed")]
#[inline]
pub fn resurrect_ped(p0: Entity) {
    invoke(0x74639FCA8E43717C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::REVIVE_INJURED_PED` — Native ID `0x773266317275327C` (`corroborated`).
///
/// - FiveM Lua alias: `ReviveInjuredPed`
/// - C++ signature: `void REVIVE_INJURED_PED(Entity p0)`
#[doc(alias = "REVIVE_INJURED_PED")]
#[doc(alias = "ReviveInjuredPed")]
#[inline]
pub fn revive_injured_ped(p0: Entity) {
    invoke(0x773266317275327C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_AI_MELEE_WEAPON_DAMAGE_MODIFIER` — Native ID `0x22BE8DAB99B9F212` (`corroborated`).
///
/// - FiveM Lua alias: `SetAiMeleeWeaponDamageModifier`
/// - C++ signature: `void SET_AI_MELEE_WEAPON_DAMAGE_MODIFIER(float p0)`
#[doc(alias = "SET_AI_MELEE_WEAPON_DAMAGE_MODIFIER")]
#[doc(alias = "SetAiMeleeWeaponDamageModifier")]
#[inline]
pub fn set_ai_melee_weapon_damage_modifier(p0: f32) {
    invoke(0x22BE8DAB99B9F212, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_AI_WEAPON_DAMAGE_MODIFIER` — Native ID `0x102CF7460E47B459` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetAiWeaponDamageModifier`
/// - C++ signature: `void SET_AI_WEAPON_DAMAGE_MODIFIER(Entity p0)`
#[doc(alias = "SET_AI_WEAPON_DAMAGE_MODIFIER")]
#[doc(alias = "SetAiWeaponDamageModifier")]
#[inline]
pub fn set_ai_weapon_damage_modifier(p0: Entity) {
    invoke(0x102CF7460E47B459, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_BLOCKING_OF_NON_TEMPORARY_EVENTS` — Native ID `0x9268240B607556B2` (`corroborated`).
///
/// - FiveM Lua alias: `SetBlockingOfNonTemporaryEvents`
/// - C++ signature: `void SET_BLOCKING_OF_NON_TEMPORARY_EVENTS(Entity p0, BOOL p1)`
#[doc(alias = "SET_BLOCKING_OF_NON_TEMPORARY_EVENTS")]
#[doc(alias = "SetBlockingOfNonTemporaryEvents")]
#[inline]
pub fn set_blocking_of_non_temporary_events(p0: Entity, p1: bool) {
    invoke(0x9268240B607556B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_BLOCKING_OF_NON_TEMPORARY_EVENTS_FOR_AMBIENT_PEDS_THIS_FRAME` — Native ID `0xBB7A09AC66EE0B5D` (`corroborated`).
///
/// - FiveM Lua alias: `SetBlockingOfNonTemporaryEventsForAmbientPedsThisFrame`
/// - C++ signature: `void SET_BLOCKING_OF_NON_TEMPORARY_EVENTS_FOR_AMBIENT_PEDS_THIS_FRAME(BOOL p0)`
#[doc(alias = "SET_BLOCKING_OF_NON_TEMPORARY_EVENTS_FOR_AMBIENT_PEDS_THIS_FRAME")]
#[doc(alias = "SetBlockingOfNonTemporaryEventsForAmbientPedsThisFrame")]
#[inline]
pub fn set_blocking_of_non_temporary_events_for_ambient_peds_this_frame(p0: bool) {
    invoke(0xBB7A09AC66EE0B5D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_COMBAT_FLOAT` — Native ID `0xBE1267E300BE4B4E` (`corroborated`).
///
/// - FiveM Lua alias: `SetCombatFloat`
/// - C++ signature: `void SET_COMBAT_FLOAT(Entity p0, int p1, float p2)`
#[doc(alias = "SET_COMBAT_FLOAT")]
#[doc(alias = "SetCombatFloat")]
#[inline]
pub fn set_combat_float(p0: Entity, p1: i32, p2: f32) {
    invoke(0xBE1267E300BE4B4E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_CORPSE_RAGDOLL_FRICTION` — Native ID `0x8794E410D8CADCC5` (`corroborated`).
///
/// - FiveM Lua alias: `SetCorpseRagdollFriction`
/// - C++ signature: `void SET_CORPSE_RAGDOLL_FRICTION(Entity p0, float p1)`
#[doc(alias = "SET_CORPSE_RAGDOLL_FRICTION")]
#[doc(alias = "SetCorpseRagdollFriction")]
#[inline]
pub fn set_corpse_ragdoll_friction(p0: Entity, p1: f32) {
    invoke(0x8794E410D8CADCC5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_CREATE_RANDOM_COPS` — Native ID `0xFDB2AC92EFD1974D` (`corroborated`).
///
/// - FiveM Lua alias: `SetCreateRandomCops`
/// - C++ signature: `void SET_CREATE_RANDOM_COPS(BOOL p0)`
#[doc(alias = "SET_CREATE_RANDOM_COPS")]
#[doc(alias = "SetCreateRandomCops")]
#[inline]
pub fn set_create_random_cops(p0: bool) {
    invoke(0xFDB2AC92EFD1974D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_DRIVER_ABILITY` — Native ID `0xFBD03A3C4E6A0057` (`corroborated`).
///
/// - FiveM Lua alias: `SetDriverAbility`
/// - C++ signature: `void SET_DRIVER_ABILITY(Entity p0, float p1)`
#[doc(alias = "SET_DRIVER_ABILITY")]
#[doc(alias = "SetDriverAbility")]
#[inline]
pub fn set_driver_ability(p0: Entity, p1: f32) {
    invoke(0xFBD03A3C4E6A0057, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_DRIVER_AGGRESSIVENESS` — Native ID `0x35EFB1C358CE09F7` (`corroborated`).
///
/// - FiveM Lua alias: `SetDriverAggressiveness`
/// - C++ signature: `void SET_DRIVER_AGGRESSIVENESS(Entity p0, float p1)`
#[doc(alias = "SET_DRIVER_AGGRESSIVENESS")]
#[doc(alias = "SetDriverAggressiveness")]
#[inline]
pub fn set_driver_aggressiveness(p0: Entity, p1: f32) {
    invoke(0x35EFB1C358CE09F7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_DRIVER_RACING_MODIFIER` — Native ID `0xF15B4D68212A50A5` (`corroborated`).
///
/// - FiveM Lua alias: `SetDriverRacingModifier`
/// - C++ signature: `void SET_DRIVER_RACING_MODIFIER(Entity p0, float p1)`
#[doc(alias = "SET_DRIVER_RACING_MODIFIER")]
#[doc(alias = "SetDriverRacingModifier")]
#[inline]
pub fn set_driver_racing_modifier(p0: Entity, p1: f32) {
    invoke(0xF15B4D68212A50A5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_ENABLE_BOUND_ANKLES` — Native ID `0xA3A703D13AD1F07A` (`corroborated`).
///
/// - FiveM Lua alias: `SetEnableBoundAnkles`
/// - C++ signature: `void SET_ENABLE_BOUND_ANKLES(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENABLE_BOUND_ANKLES")]
#[doc(alias = "SetEnableBoundAnkles")]
#[inline]
pub fn set_enable_bound_ankles(p0: Entity, p1: bool) {
    invoke(0xA3A703D13AD1F07A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_ENABLE_HANDCUFFS` — Native ID `0x2A9ABD0520E5074A` (`corroborated`).
///
/// - FiveM Lua alias: `SetEnableHandcuffs`
/// - C++ signature: `void SET_ENABLE_HANDCUFFS(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_ENABLE_HANDCUFFS")]
#[doc(alias = "SetEnableHandcuffs")]
#[inline]
pub fn set_enable_handcuffs(p0: Entity, p1: bool, p2: bool) {
    invoke(0x2A9ABD0520E5074A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_ENABLE_PED_ENVEFF_SCALE` — Native ID `0x59A52021D56E49E8` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetEnablePedEnveffScale`
/// - C++ signature: `void SET_ENABLE_PED_ENVEFF_SCALE(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENABLE_PED_ENVEFF_SCALE")]
#[doc(alias = "SetEnablePedEnveffScale")]
#[inline]
pub fn set_enable_ped_enveff_scale(p0: Entity, p1: bool) {
    invoke(0x59A52021D56E49E8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_FORCE_FOOTSTEP_UPDATE` — Native ID `0x8132D53686975CF3` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetForceFootstepUpdate`
/// - C++ signature: `void SET_FORCE_FOOTSTEP_UPDATE(Entity p0, int p1)`
#[doc(alias = "SET_FORCE_FOOTSTEP_UPDATE")]
#[doc(alias = "SetForceFootstepUpdate")]
#[inline]
pub fn set_force_footstep_update(p0: Entity, p1: i32) {
    invoke(0x8132D53686975CF3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_GROUP_FORMATION` — Native ID `0x508173E131D0A03C` (`corroborated`).
///
/// - FiveM Lua alias: `SetGroupFormation`
/// - C++ signature: `void SET_GROUP_FORMATION(Entity p0, int p1)`
#[doc(alias = "SET_GROUP_FORMATION")]
#[doc(alias = "SetGroupFormation")]
#[inline]
pub fn set_group_formation(p0: Entity, p1: i32) {
    invoke(0x508173E131D0A03C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_GROUP_FORMATION_SPACING` — Native ID `0xB3D736E9E262BAFF` (`corroborated`).
///
/// - FiveM Lua alias: `SetGroupFormationSpacing`
/// - C++ signature: `void SET_GROUP_FORMATION_SPACING(Entity p0, float p1, float p2, float p3)`
#[doc(alias = "SET_GROUP_FORMATION_SPACING")]
#[doc(alias = "SetGroupFormationSpacing")]
#[inline]
pub fn set_group_formation_spacing(p0: Entity, p1: f32, p2: f32, p3: f32) {
    invoke(0xB3D736E9E262BAFF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::SET_GROUP_SEPARATION_RANGE` — Native ID `0x73011B1BBEFD387A` (`corroborated`).
///
/// - FiveM Lua alias: `SetGroupSeparationRange`
/// - C++ signature: `void SET_GROUP_SEPARATION_RANGE(Entity p0, float p1)`
#[doc(alias = "SET_GROUP_SEPARATION_RANGE")]
#[doc(alias = "SetGroupSeparationRange")]
#[inline]
pub fn set_group_separation_range(p0: Entity, p1: f32) {
    invoke(0x73011B1BBEFD387A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_IK_TARGET` — Native ID `0x903113263CD8863E` (`corroborated`).
///
/// - FiveM Lua alias: `SetIkTarget`
/// - C++ signature: `void SET_IK_TARGET(Entity p0, int p1, Entity p2, int p3, Vector3 p4, int p5, int p6, int p7)`
#[doc(alias = "SET_IK_TARGET")]
#[doc(alias = "SetIkTarget")]
#[inline]
pub fn set_ik_target(p0: Entity, p1: i32, p2: Entity, p3: i32, p4: Vector3, p5: i32, p6: i32, p7: i32) {
    invoke(0x903113263CD8863E, |args| {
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

/// `PED::SET_LOOTING_FLAG` — Native ID `0xFE4B3F689A960CE5` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetLootingFlag`
/// - C++ signature: `void SET_LOOTING_FLAG(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_LOOTING_FLAG")]
#[doc(alias = "SetLootingFlag")]
#[inline]
pub fn set_looting_flag(p0: Entity, p1: i32, p2: bool) {
    invoke(0xFE4B3F689A960CE5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_ACCURACY` — Native ID `0xE2B62149851047A3` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedAccuracy`
/// - C++ signature: `void SET_PED_ACCURACY(Entity p0, int p1)`
#[doc(alias = "SET_PED_ACCURACY")]
#[doc(alias = "SetPedAccuracy")]
#[inline]
pub fn set_ped_accuracy(p0: Entity, p1: i32) {
    invoke(0xE2B62149851047A3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_AS_GROUP_LEADER` — Native ID `0xAB9A0431D587E69F` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedAsGroupLeader`
/// - C++ signature: `void SET_PED_AS_GROUP_LEADER(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "SET_PED_AS_GROUP_LEADER")]
#[doc(alias = "SetPedAsGroupLeader")]
#[inline]
pub fn set_ped_as_group_leader(p0: Entity, p1: Entity, p2: bool) {
    invoke(0xAB9A0431D587E69F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_AS_GROUP_MEMBER` — Native ID `0x9A24CE4A60CB7F01` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedAsGroupMember`
/// - C++ signature: `void SET_PED_AS_GROUP_MEMBER(Entity p0, Entity p1)`
#[doc(alias = "SET_PED_AS_GROUP_MEMBER")]
#[doc(alias = "SetPedAsGroupMember")]
#[inline]
pub fn set_ped_as_group_member(p0: Entity, p1: Entity) {
    invoke(0x9A24CE4A60CB7F01, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_BOUNDS_ORIENTATION` — Native ID `0xF7BC525D02CEA2CF` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetPedBoundsOrientation`
/// - C++ signature: `void SET_PED_BOUNDS_ORIENTATION(Entity p0, float p1)`
#[doc(alias = "SET_PED_BOUNDS_ORIENTATION")]
#[doc(alias = "SetPedBoundsOrientation")]
#[inline]
pub fn set_ped_bounds_orientation(p0: Entity, p1: f32) {
    invoke(0xF7BC525D02CEA2CF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_ARM_IK` — Native ID `0xEC4B37BE93C4B292` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanArmIk`
/// - C++ signature: `void SET_PED_CAN_ARM_IK(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_CAN_ARM_IK")]
#[doc(alias = "SetPedCanArmIk")]
#[inline]
pub fn set_ped_can_arm_ik(p0: Entity, p1: bool) {
    invoke(0xEC4B37BE93C4B292, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE` — Native ID `0xE4B883B7859ACA96` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanBeKnockedOffVehicle`
/// - C++ signature: `void SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE(Entity p0, int p1)`
#[doc(alias = "SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE")]
#[doc(alias = "SetPedCanBeKnockedOffVehicle")]
#[inline]
pub fn set_ped_can_be_knocked_off_vehicle(p0: Entity, p1: i32) {
    invoke(0xE4B883B7859ACA96, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_BE_TARGETED_WHEN_INJURED` — Native ID `0x067870A89C73FC4F` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanBeTargetedWhenInjured`
/// - C++ signature: `void SET_PED_CAN_BE_TARGETED_WHEN_INJURED(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_CAN_BE_TARGETED_WHEN_INJURED")]
#[doc(alias = "SetPedCanBeTargetedWhenInjured")]
#[inline]
pub fn set_ped_can_be_targeted_when_injured(p0: Entity, p1: bool) {
    invoke(0x067870A89C73FC4F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_HEAD_IK` — Native ID `0xD3AACF233EE3E7F6` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanHeadIk`
/// - C++ signature: `void SET_PED_CAN_HEAD_IK(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_CAN_HEAD_IK")]
#[doc(alias = "SetPedCanHeadIk")]
#[inline]
pub fn set_ped_can_head_ik(p0: Entity, p1: bool) {
    invoke(0xD3AACF233EE3E7F6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_PLAY_AMBIENT_ANIMS` — Native ID `0x66DA58F19C8C2ECB` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanPlayAmbientAnims`
/// - C++ signature: `void SET_PED_CAN_PLAY_AMBIENT_ANIMS(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_CAN_PLAY_AMBIENT_ANIMS")]
#[doc(alias = "SetPedCanPlayAmbientAnims")]
#[inline]
pub fn set_ped_can_play_ambient_anims(p0: Entity, p1: bool) {
    invoke(0x66DA58F19C8C2ECB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_PLAY_AMBIENT_BASE_ANIMS` — Native ID `0xEADAB8BFF14FA7A2` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanPlayAmbientBaseAnims`
/// - C++ signature: `void SET_PED_CAN_PLAY_AMBIENT_BASE_ANIMS(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_CAN_PLAY_AMBIENT_BASE_ANIMS")]
#[doc(alias = "SetPedCanPlayAmbientBaseAnims")]
#[inline]
pub fn set_ped_can_play_ambient_base_anims(p0: Entity, p1: bool) {
    invoke(0xEADAB8BFF14FA7A2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_PLAY_GESTURE_ANIMS` — Native ID `0xCDFA7FDB450DF3AB` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanPlayGestureAnims`
/// - C++ signature: `void SET_PED_CAN_PLAY_GESTURE_ANIMS(Entity p0, BOOL p1, int p2)`
#[doc(alias = "SET_PED_CAN_PLAY_GESTURE_ANIMS")]
#[doc(alias = "SetPedCanPlayGestureAnims")]
#[inline]
pub fn set_ped_can_play_gesture_anims(p0: Entity, p1: bool, p2: i32) {
    invoke(0xCDFA7FDB450DF3AB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_CAN_RAGDOLL` — Native ID `0xA95AB1D54ED7C88F` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanRagdoll`
/// - C++ signature: `void SET_PED_CAN_RAGDOLL(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_CAN_RAGDOLL")]
#[doc(alias = "SetPedCanRagdoll")]
#[inline]
pub fn set_ped_can_ragdoll(p0: Entity, p1: bool) {
    invoke(0xA95AB1D54ED7C88F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT` — Native ID `0x16F545DA2066C11A` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanRagdollFromPlayerImpact`
/// - C++ signature: `void SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT")]
#[doc(alias = "SetPedCanRagdollFromPlayerImpact")]
#[inline]
pub fn set_ped_can_ragdoll_from_player_impact(p0: Entity, p1: bool) {
    invoke(0x16F545DA2066C11A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAN_TELEPORT_TO_GROUP_LEADER` — Native ID `0x4C0DB9B8D1D0BDBF` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanTeleportToGroupLeader`
/// - C++ signature: `void SET_PED_CAN_TELEPORT_TO_GROUP_LEADER(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "SET_PED_CAN_TELEPORT_TO_GROUP_LEADER")]
#[doc(alias = "SetPedCanTeleportToGroupLeader")]
#[inline]
pub fn set_ped_can_teleport_to_group_leader(p0: Entity, p1: Entity, p2: bool) {
    invoke(0x4C0DB9B8D1D0BDBF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_CAN_USE_AUTO_CONVERSATION_LOOKAT` — Native ID `0xF9BCB98713B97913` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCanUseAutoConversationLookat`
/// - C++ signature: `void SET_PED_CAN_USE_AUTO_CONVERSATION_LOOKAT(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_CAN_USE_AUTO_CONVERSATION_LOOKAT")]
#[doc(alias = "SetPedCanUseAutoConversationLookat")]
#[inline]
pub fn set_ped_can_use_auto_conversation_lookat(p0: Entity, p1: bool) {
    invoke(0xF9BCB98713B97913, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CAPSULE` — Native ID `0x137CC21DC9B20A99` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCapsule`
/// - C++ signature: `void SET_PED_CAPSULE(Entity p0, float p1, BOOL p2)`
#[doc(alias = "SET_PED_CAPSULE")]
#[doc(alias = "SetPedCapsule")]
#[inline]
pub fn set_ped_capsule(p0: Entity, p1: f32, p2: bool) {
    invoke(0x137CC21DC9B20A99, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_COMBAT_ABILITY` — Native ID `0xC94D0257389DD3F2` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCombatAbility`
/// - C++ signature: `void SET_PED_COMBAT_ABILITY(Entity p0, int p1)`
#[doc(alias = "SET_PED_COMBAT_ABILITY")]
#[doc(alias = "SetPedCombatAbility")]
#[inline]
pub fn set_ped_combat_ability(p0: Entity, p1: i32) {
    invoke(0xC94D0257389DD3F2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_COMBAT_ATTRIBUTES` — Native ID `0xF86A1FE660886B8C` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCombatAttributes`
/// - C++ signature: `void SET_PED_COMBAT_ATTRIBUTES(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_PED_COMBAT_ATTRIBUTES")]
#[doc(alias = "SetPedCombatAttributes")]
#[inline]
pub fn set_ped_combat_attributes(p0: Entity, p1: i32, p2: bool) {
    invoke(0xF86A1FE660886B8C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_COMBAT_MOVEMENT` — Native ID `0x65042FA8B2635EFF` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCombatMovement`
/// - C++ signature: `void SET_PED_COMBAT_MOVEMENT(Entity p0, int p1)`
#[doc(alias = "SET_PED_COMBAT_MOVEMENT")]
#[doc(alias = "SetPedCombatMovement")]
#[inline]
pub fn set_ped_combat_movement(p0: Entity, p1: i32) {
    invoke(0x65042FA8B2635EFF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_COMBAT_RANGE` — Native ID `0x4DC1B684C39F98B8` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCombatRange`
/// - C++ signature: `void SET_PED_COMBAT_RANGE(Entity p0, int p1)`
#[doc(alias = "SET_PED_COMBAT_RANGE")]
#[doc(alias = "SetPedCombatRange")]
#[inline]
pub fn set_ped_combat_range(p0: Entity, p1: i32) {
    invoke(0x4DC1B684C39F98B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_CONFIG_FLAG` — Native ID `0x40BE3B9CE6EC01B3` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedConfigFlag`
/// - C++ signature: `void SET_PED_CONFIG_FLAG(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_PED_CONFIG_FLAG")]
#[doc(alias = "SetPedConfigFlag")]
#[inline]
pub fn set_ped_config_flag(p0: Entity, p1: i32, p2: bool) {
    invoke(0x40BE3B9CE6EC01B3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_DEFENSIVE_AREA_DIRECTION` — Native ID `0xC5B50052BEC39389` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedDefensiveAreaDirection`
/// - C++ signature: `void SET_PED_DEFENSIVE_AREA_DIRECTION(Entity p0, Vector3 p1, BOOL p2)`
#[doc(alias = "SET_PED_DEFENSIVE_AREA_DIRECTION")]
#[doc(alias = "SetPedDefensiveAreaDirection")]
#[inline]
pub fn set_ped_defensive_area_direction(p0: Entity, p1: Vector3, p2: bool) {
    invoke(0xC5B50052BEC39389, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_DEFENSIVE_AREA_VOLUME` — Native ID `0x7EBB327E03C24663` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedDefensiveAreaVolume`
/// - C++ signature: `void SET_PED_DEFENSIVE_AREA_VOLUME(Entity p0, int p1, BOOL p2, BOOL p3, BOOL p4)`
#[doc(alias = "SET_PED_DEFENSIVE_AREA_VOLUME")]
#[doc(alias = "SetPedDefensiveAreaVolume")]
#[inline]
pub fn set_ped_defensive_area_volume(p0: Entity, p1: i32, p2: bool, p3: bool, p4: bool) {
    invoke(0x7EBB327E03C24663, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::SET_PED_DENSITY_MULTIPLIER_THIS_FRAME` — Native ID `0x20E10293D13ADD21` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetPedDensityMultiplierThisFrame`
/// - C++ signature: `void SET_PED_DENSITY_MULTIPLIER_THIS_FRAME(float p0)`
#[doc(alias = "SET_PED_DENSITY_MULTIPLIER_THIS_FRAME")]
#[doc(alias = "SetPedDensityMultiplierThisFrame")]
#[inline]
pub fn set_ped_density_multiplier_this_frame(p0: f32) {
    invoke(0x20E10293D13ADD21, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_PED_DESIRED_HEADING` — Native ID `0xD557018F55A58131` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedDesiredHeading`
/// - C++ signature: `void SET_PED_DESIRED_HEADING(Entity p0, float p1)`
#[doc(alias = "SET_PED_DESIRED_HEADING")]
#[doc(alias = "SetPedDesiredHeading")]
#[inline]
pub fn set_ped_desired_heading(p0: Entity, p1: f32) {
    invoke(0xD557018F55A58131, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_EMISSIVE_SCALE` — Native ID `0x904A2993EA9F3327` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetPedEmissiveScale`
/// - C++ signature: `void SET_PED_EMISSIVE_SCALE(Entity p0, float p1)`
#[doc(alias = "SET_PED_EMISSIVE_SCALE")]
#[doc(alias = "SetPedEmissiveScale")]
#[inline]
pub fn set_ped_emissive_scale(p0: Entity, p1: f32) {
    invoke(0x904A2993EA9F3327, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_FIRING_PATTERN` — Native ID `0x5ED52756653A880A` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedFiringPattern`
/// - C++ signature: `void SET_PED_FIRING_PATTERN(Entity p0, Hash p1)`
#[doc(alias = "SET_PED_FIRING_PATTERN")]
#[doc(alias = "SetPedFiringPattern")]
#[inline]
pub fn set_ped_firing_pattern(p0: Entity, p1: Hash) {
    invoke(0x5ED52756653A880A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_FLEE_ATTRIBUTES` — Native ID `0x837128368F5D2EEC` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetPedFleeAttributes`
/// - C++ signature: `void SET_PED_FLEE_ATTRIBUTES(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_PED_FLEE_ATTRIBUTES")]
#[doc(alias = "SetPedFleeAttributes")]
#[inline]
pub fn set_ped_flee_attributes(p0: Entity, p1: i32, p2: bool) {
    invoke(0x837128368F5D2EEC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_GRAVITY` — Native ID `0x495269F5600BB849` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedGravity`
/// - C++ signature: `void SET_PED_GRAVITY(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_GRAVITY")]
#[doc(alias = "SetPedGravity")]
#[inline]
pub fn set_ped_gravity(p0: Entity, p1: bool) {
    invoke(0x495269F5600BB849, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_GROUP_MEMBER_PASSENGER_INDEX` — Native ID `0x139430C3F4224726` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedGroupMemberPassengerIndex`
/// - C++ signature: `void SET_PED_GROUP_MEMBER_PASSENGER_INDEX(Entity p0, int p1)`
#[doc(alias = "SET_PED_GROUP_MEMBER_PASSENGER_INDEX")]
#[doc(alias = "SetPedGroupMemberPassengerIndex")]
#[inline]
pub fn set_ped_group_member_passenger_index(p0: Entity, p1: i32) {
    invoke(0x139430C3F4224726, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_INTO_VEHICLE` — Native ID `0x61E3F9C208A4F29D` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedIntoVehicle`
/// - C++ signature: `void SET_PED_INTO_VEHICLE(Entity p0, Entity p1, int p2)`
#[doc(alias = "SET_PED_INTO_VEHICLE")]
#[doc(alias = "SetPedIntoVehicle")]
#[inline]
pub fn set_ped_into_vehicle(p0: Entity, p1: Entity, p2: i32) {
    invoke(0x61E3F9C208A4F29D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_IS_IGNORED_BY_AUTO_OPEN_DOORS` — Native ID `0x2291AF73CC59F274` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedIsIgnoredByAutoOpenDoors`
/// - C++ signature: `void SET_PED_IS_IGNORED_BY_AUTO_OPEN_DOORS(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_IS_IGNORED_BY_AUTO_OPEN_DOORS")]
#[doc(alias = "SetPedIsIgnoredByAutoOpenDoors")]
#[inline]
pub fn set_ped_is_ignored_by_auto_open_doors(p0: Entity, p1: bool) {
    invoke(0x2291AF73CC59F274, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_KEEP_TASK` — Native ID `0xF043FD1068E2C789` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedKeepTask`
/// - C++ signature: `void SET_PED_KEEP_TASK(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_KEEP_TASK")]
#[doc(alias = "SetPedKeepTask")]
#[inline]
pub fn set_ped_keep_task(p0: Entity, p1: bool) {
    invoke(0xF043FD1068E2C789, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_LASSO_HOGTIE_FLAG` — Native ID `0xF3E72068519FFBED` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedLassoHogtieFlag`
/// - C++ signature: `void SET_PED_LASSO_HOGTIE_FLAG(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_PED_LASSO_HOGTIE_FLAG")]
#[doc(alias = "SetPedLassoHogtieFlag")]
#[inline]
pub fn set_ped_lasso_hogtie_flag(p0: Entity, p1: i32, p2: bool) {
    invoke(0xF3E72068519FFBED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_LEG_IK_MODE` — Native ID `0x900601423C690A47` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedLegIkMode`
/// - C++ signature: `void SET_PED_LEG_IK_MODE(Entity p0, int p1)`
#[doc(alias = "SET_PED_LEG_IK_MODE")]
#[doc(alias = "SetPedLegIkMode")]
#[inline]
pub fn set_ped_leg_ik_mode(p0: Entity, p1: i32) {
    invoke(0x900601423C690A47, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_MAX_HEALTH` — Native ID `0xB0CBE62C0A09C873` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedMaxHealth`
/// - C++ signature: `void SET_PED_MAX_HEALTH(Entity p0, int p1)`
#[doc(alias = "SET_PED_MAX_HEALTH")]
#[doc(alias = "SetPedMaxHealth")]
#[inline]
pub fn set_ped_max_health(p0: Entity, p1: i32) {
    invoke(0xB0CBE62C0A09C873, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_MAX_MOVE_BLEND_RATIO` — Native ID `0xBD882D146BFE0D2D` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetPedMaxMoveBlendRatio`
/// - C++ signature: `void SET_PED_MAX_MOVE_BLEND_RATIO(Entity p0, float p1)`
#[doc(alias = "SET_PED_MAX_MOVE_BLEND_RATIO")]
#[doc(alias = "SetPedMaxMoveBlendRatio")]
#[inline]
pub fn set_ped_max_move_blend_ratio(p0: Entity, p1: f32) {
    invoke(0xBD882D146BFE0D2D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_MAX_TIME_IN_WATER` — Native ID `0xF99DEEC2BC37AE96` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedMaxTimeInWater`
/// - C++ signature: `void SET_PED_MAX_TIME_IN_WATER(Entity p0, float p1)`
#[doc(alias = "SET_PED_MAX_TIME_IN_WATER")]
#[doc(alias = "SetPedMaxTimeInWater")]
#[inline]
pub fn set_ped_max_time_in_water(p0: Entity, p1: f32) {
    invoke(0xF99DEEC2BC37AE96, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_MAX_TIME_UNDERWATER` — Native ID `0xD7261ADD945BD73A` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedMaxTimeUnderwater`
/// - C++ signature: `void SET_PED_MAX_TIME_UNDERWATER(Entity p0, float p1)`
#[doc(alias = "SET_PED_MAX_TIME_UNDERWATER")]
#[doc(alias = "SetPedMaxTimeUnderwater")]
#[inline]
pub fn set_ped_max_time_underwater(p0: Entity, p1: f32) {
    invoke(0xD7261ADD945BD73A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_MONEY` — Native ID `0x797B3E4A563769F1` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedMoney`
/// - C++ signature: `void SET_PED_MONEY(Entity p0, int p1)`
#[doc(alias = "SET_PED_MONEY")]
#[doc(alias = "SetPedMoney")]
#[inline]
pub fn set_ped_money(p0: Entity, p1: i32) {
    invoke(0x797B3E4A563769F1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_MOVE_RATE_OVERRIDE` — Native ID `0x5AF5C62EF7A407F0` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedMoveRateOverride`
/// - C++ signature: `void SET_PED_MOVE_RATE_OVERRIDE(Entity p0, float p1)`
#[doc(alias = "SET_PED_MOVE_RATE_OVERRIDE")]
#[doc(alias = "SetPedMoveRateOverride")]
#[inline]
pub fn set_ped_move_rate_override(p0: Entity, p1: f32) {
    invoke(0x5AF5C62EF7A407F0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_PLAYS_HEAD_ON_HORN_ANIM_WHEN_DIES_IN_VEHICLE` — Native ID `0x58A512C26B26B40E` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedPlaysHeadOnHornAnimWhenDiesInVehicle`
/// - C++ signature: `void SET_PED_PLAYS_HEAD_ON_HORN_ANIM_WHEN_DIES_IN_VEHICLE(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_PLAYS_HEAD_ON_HORN_ANIM_WHEN_DIES_IN_VEHICLE")]
#[doc(alias = "SetPedPlaysHeadOnHornAnimWhenDiesInVehicle")]
#[inline]
pub fn set_ped_plays_head_on_horn_anim_when_dies_in_vehicle(p0: Entity, p1: bool) {
    invoke(0x58A512C26B26B40E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH` — Native ID `0xAE786617524C0DF9` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedRelationshipGroupDefaultHash`
/// - C++ signature: `void SET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH(Entity p0, Hash p1)`
#[doc(alias = "SET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH")]
#[doc(alias = "SetPedRelationshipGroupDefaultHash")]
#[inline]
pub fn set_ped_relationship_group_default_hash(p0: Entity, p1: Hash) {
    invoke(0xAE786617524C0DF9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_RELATIONSHIP_GROUP_HASH` — Native ID `0x7D62226D37F58B53` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedRelationshipGroupHash`
/// - C++ signature: `void SET_PED_RELATIONSHIP_GROUP_HASH(Entity p0, Hash p1)`
#[doc(alias = "SET_PED_RELATIONSHIP_GROUP_HASH")]
#[doc(alias = "SetPedRelationshipGroupHash")]
#[inline]
pub fn set_ped_relationship_group_hash(p0: Entity, p1: Hash) {
    invoke(0x7D62226D37F58B53, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_SHOOT_RATE` — Native ID `0x66F8AD239EB25FDD` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedShootRate`
/// - C++ signature: `void SET_PED_SHOOT_RATE(Entity p0, int p1)`
#[doc(alias = "SET_PED_SHOOT_RATE")]
#[doc(alias = "SetPedShootRate")]
#[inline]
pub fn set_ped_shoot_rate(p0: Entity, p1: i32) {
    invoke(0x66F8AD239EB25FDD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_SHOULD_PLAY_COMBAT_SCENARIO_EXIT` — Native ID `0x81C4E1157FDF6D4F` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedShouldPlayCombatScenarioExit`
/// - C++ signature: `BOOL SET_PED_SHOULD_PLAY_COMBAT_SCENARIO_EXIT(Entity p0, Vector3 p1, int p2)`
#[doc(alias = "SET_PED_SHOULD_PLAY_COMBAT_SCENARIO_EXIT")]
#[doc(alias = "SetPedShouldPlayCombatScenarioExit")]
#[inline]
pub fn set_ped_should_play_combat_scenario_exit(p0: Entity, p1: Vector3, p2: i32) -> bool {
    invoke(0x81C4E1157FDF6D4F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_SHOULD_PLAY_DIRECTED_NORMAL_SCENARIO_EXIT` — Native ID `0x1F7B846F1396CA14` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedShouldPlayDirectedNormalScenarioExit`
/// - C++ signature: `BOOL SET_PED_SHOULD_PLAY_DIRECTED_NORMAL_SCENARIO_EXIT(Entity p0, Vector3 p1)`
#[doc(alias = "SET_PED_SHOULD_PLAY_DIRECTED_NORMAL_SCENARIO_EXIT")]
#[doc(alias = "SetPedShouldPlayDirectedNormalScenarioExit")]
#[inline]
pub fn set_ped_should_play_directed_normal_scenario_exit(p0: Entity, p1: Vector3) -> bool {
    invoke(0x1F7B846F1396CA14, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_SHOULD_PLAY_EMOTIONAL_SCENARIO_EXIT` — Native ID `0xFE2D22B89D0252A1` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetPedShouldPlayEmotionalScenarioExit`
/// - C++ signature: `BOOL SET_PED_SHOULD_PLAY_EMOTIONAL_SCENARIO_EXIT(Entity p0, Vector3 p1, int p2)`
#[doc(alias = "SET_PED_SHOULD_PLAY_EMOTIONAL_SCENARIO_EXIT")]
#[doc(alias = "SetPedShouldPlayEmotionalScenarioExit")]
#[inline]
pub fn set_ped_should_play_emotional_scenario_exit(p0: Entity, p1: Vector3, p2: i32) -> bool {
    invoke(0xFE2D22B89D0252A1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_SHOULD_PLAY_FLEE_SCENARIO_EXIT` — Native ID `0x13CCE58F11127050` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedShouldPlayFleeScenarioExit`
/// - C++ signature: `BOOL SET_PED_SHOULD_PLAY_FLEE_SCENARIO_EXIT(Entity p0, Vector3 p1, int p2)`
#[doc(alias = "SET_PED_SHOULD_PLAY_FLEE_SCENARIO_EXIT")]
#[doc(alias = "SetPedShouldPlayFleeScenarioExit")]
#[inline]
pub fn set_ped_should_play_flee_scenario_exit(p0: Entity, p1: Vector3, p2: i32) -> bool {
    invoke(0x13CCE58F11127050, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_SHOULD_PLAY_IMMEDIATE_SCENARIO_EXIT` — Native ID `0xADDBC5CF0E3FC5AC` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedShouldPlayImmediateScenarioExit`
/// - C++ signature: `void SET_PED_SHOULD_PLAY_IMMEDIATE_SCENARIO_EXIT(Entity p0)`
#[doc(alias = "SET_PED_SHOULD_PLAY_IMMEDIATE_SCENARIO_EXIT")]
#[doc(alias = "SetPedShouldPlayImmediateScenarioExit")]
#[inline]
pub fn set_ped_should_play_immediate_scenario_exit(p0: Entity) {
    invoke(0xADDBC5CF0E3FC5AC, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_PED_SHOULD_PLAY_NORMAL_SCENARIO_EXIT` — Native ID `0xB0D524675C56D663` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedShouldPlayNormalScenarioExit`
/// - C++ signature: `void SET_PED_SHOULD_PLAY_NORMAL_SCENARIO_EXIT(Entity p0)`
#[doc(alias = "SET_PED_SHOULD_PLAY_NORMAL_SCENARIO_EXIT")]
#[doc(alias = "SetPedShouldPlayNormalScenarioExit")]
#[inline]
pub fn set_ped_should_play_normal_scenario_exit(p0: Entity) {
    invoke(0xB0D524675C56D663, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_PED_SHOULD_PLAY_QUICK_SCENARIO_EXIT` — Native ID `0x6D68EE83B9C7FCBD` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedShouldPlayQuickScenarioExit`
/// - C++ signature: `BOOL SET_PED_SHOULD_PLAY_QUICK_SCENARIO_EXIT(Entity p0, Vector3 p1, int p2)`
#[doc(alias = "SET_PED_SHOULD_PLAY_QUICK_SCENARIO_EXIT")]
#[doc(alias = "SetPedShouldPlayQuickScenarioExit")]
#[inline]
pub fn set_ped_should_play_quick_scenario_exit(p0: Entity, p1: Vector3, p2: i32) -> bool {
    invoke(0x6D68EE83B9C7FCBD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_SPHERE_DEFENSIVE_AREA` — Native ID `0x8C68B7FB62CEAE5C` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedSphereDefensiveArea`
/// - C++ signature: `void SET_PED_SPHERE_DEFENSIVE_AREA(Entity p0, Vector3 p1, float p2, BOOL p3, BOOL p4, BOOL p5)`
#[doc(alias = "SET_PED_SPHERE_DEFENSIVE_AREA")]
#[doc(alias = "SetPedSphereDefensiveArea")]
#[inline]
pub fn set_ped_sphere_defensive_area(p0: Entity, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: bool) {
    invoke(0x8C68B7FB62CEAE5C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PED::SET_PED_SWEAT` — Native ID `0xA69C82E0D84FBFA0` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedSweat`
/// - C++ signature: `void SET_PED_SWEAT(Entity p0, float p1)`
#[doc(alias = "SET_PED_SWEAT")]
#[doc(alias = "SetPedSweat")]
#[inline]
pub fn set_ped_sweat(p0: Entity, p1: f32) {
    invoke(0xA69C82E0D84FBFA0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_TARGET_LOSS_RESPONSE` — Native ID `0x67DC25B5F8FC46F8` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedTargetLossResponse`
/// - C++ signature: `void SET_PED_TARGET_LOSS_RESPONSE(Entity p0, int p1)`
#[doc(alias = "SET_PED_TARGET_LOSS_RESPONSE")]
#[doc(alias = "SetPedTargetLossResponse")]
#[inline]
pub fn set_ped_target_loss_response(p0: Entity, p1: i32) {
    invoke(0x67DC25B5F8FC46F8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER` — Native ID `0xEE484EF528851B79` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetPedToPlayerWeaponDamageModifier`
/// - C++ signature: `void SET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER(Entity p0, float p1)`
#[doc(alias = "SET_PED_TO_PLAYER_WEAPON_DAMAGE_MODIFIER")]
#[doc(alias = "SetPedToPlayerWeaponDamageModifier")]
#[inline]
pub fn set_ped_to_player_weapon_damage_modifier(p0: Entity, p1: f32) {
    invoke(0xEE484EF528851B79, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_UPPER_BODY_DAMAGE_ONLY` — Native ID `0xAA6EFD3E734DAAC3` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetPedUpperBodyDamageOnly`
/// - C++ signature: `void SET_PED_UPPER_BODY_DAMAGE_ONLY(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_UPPER_BODY_DAMAGE_ONLY")]
#[doc(alias = "SetPedUpperBodyDamageOnly")]
#[inline]
pub fn set_ped_upper_body_damage_only(p0: Entity, p1: bool) {
    invoke(0xAA6EFD3E734DAAC3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_PED_USING_ACTION_MODE` — Native ID `0x1F04AC9828A5330A` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedUsingActionMode`
/// - C++ signature: `void SET_PED_USING_ACTION_MODE(Entity p0, BOOL p1, int p2)`
#[doc(alias = "SET_PED_USING_ACTION_MODE")]
#[doc(alias = "SetPedUsingActionMode")]
#[inline]
pub fn set_ped_using_action_mode(p0: Entity, p1: bool, p2: i32) {
    invoke(0x1F04AC9828A5330A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_PED_WETNESS_ENABLED_THIS_FRAME` — Native ID `0xF84ACFE64AB7A1B6` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedWetnessEnabledThisFrame`
/// - C++ signature: `void SET_PED_WETNESS_ENABLED_THIS_FRAME(Entity p0)`
#[doc(alias = "SET_PED_WETNESS_ENABLED_THIS_FRAME")]
#[doc(alias = "SetPedWetnessEnabledThisFrame")]
#[inline]
pub fn set_ped_wetness_enabled_this_frame(p0: Entity) {
    invoke(0xF84ACFE64AB7A1B6, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_PED_WETNESS_HEIGHT` — Native ID `0x2DA8E55FBB349BB8` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedWetnessHeight`
/// - C++ signature: `void SET_PED_WETNESS_HEIGHT(Entity p0, float p1)`
#[doc(alias = "SET_PED_WETNESS_HEIGHT")]
#[doc(alias = "SetPedWetnessHeight")]
#[inline]
pub fn set_ped_wetness_height(p0: Entity, p1: f32) {
    invoke(0x2DA8E55FBB349BB8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_POP_CONTROL_SPHERE_THIS_FRAME` — Native ID `0xC8DA141170B917D8` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetPopControlSphereThisFrame`
/// - C++ signature: `void SET_POP_CONTROL_SPHERE_THIS_FRAME(Vector3 p0, float p1, float p2)`
#[doc(alias = "SET_POP_CONTROL_SPHERE_THIS_FRAME")]
#[doc(alias = "SetPopControlSphereThisFrame")]
#[inline]
pub fn set_pop_control_sphere_this_frame(p0: Vector3, p1: f32, p2: f32) {
    invoke(0xC8DA141170B917D8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_RAGDOLL_BLOCKING_FLAGS` — Native ID `0x988D727BD996A138` (`corroborated`).
///
/// - FiveM Lua alias: `SetRagdollBlockingFlags`
/// - C++ signature: `void SET_RAGDOLL_BLOCKING_FLAGS(Entity p0, int p1)`
#[doc(alias = "SET_RAGDOLL_BLOCKING_FLAGS")]
#[doc(alias = "SetRagdollBlockingFlags")]
#[inline]
pub fn set_ragdoll_blocking_flags(p0: Entity, p1: i32) {
    invoke(0x988D727BD996A138, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_RELATIONSHIP_BETWEEN_GROUPS` — Native ID `0xC8A5C85240DA1476` (`corroborated`).
///
/// - FiveM Lua alias: `SetRelationshipBetweenGroups`
/// - C++ signature: `void SET_RELATIONSHIP_BETWEEN_GROUPS(int p0, Hash p1, Hash p2)`
#[doc(alias = "SET_RELATIONSHIP_BETWEEN_GROUPS")]
#[doc(alias = "SetRelationshipBetweenGroups")]
#[inline]
pub fn set_relationship_between_groups(p0: i32, p1: Hash, p2: Hash) {
    invoke(0xC8A5C85240DA1476, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::SET_RELATIONSHIP_GROUP_AFFECTS_WANTED_LEVEL` — Native ID `0x72B764C3DFEE0542` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetRelationshipGroupAffectsWantedLevel`
/// - C++ signature: `void SET_RELATIONSHIP_GROUP_AFFECTS_WANTED_LEVEL(Hash p0, BOOL p1)`
#[doc(alias = "SET_RELATIONSHIP_GROUP_AFFECTS_WANTED_LEVEL")]
#[doc(alias = "SetRelationshipGroupAffectsWantedLevel")]
#[inline]
pub fn set_relationship_group_affects_wanted_level(p0: Hash, p1: bool) {
    invoke(0x72B764C3DFEE0542, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME` — Native ID `0x5E3FC76785AA9EBC` (`corroborated`).
///
/// - FiveM Lua alias: `SetScenarioPedDensityMultiplierThisFrame`
/// - C++ signature: `void SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME(float p0)`
#[doc(alias = "SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME")]
#[doc(alias = "SetScenarioPedDensityMultiplierThisFrame")]
#[inline]
pub fn set_scenario_ped_density_multiplier_this_frame(p0: f32) {
    invoke(0x5E3FC76785AA9EBC, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::SET_SCRIPTED_ANIM_SEAT_OFFSET` — Native ID `0xD9020AF1FD9C13AF` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetScriptedAnimSeatOffset`
/// - C++ signature: `void SET_SCRIPTED_ANIM_SEAT_OFFSET(Entity p0, float p1)`
#[doc(alias = "SET_SCRIPTED_ANIM_SEAT_OFFSET")]
#[doc(alias = "SetScriptedAnimSeatOffset")]
#[inline]
pub fn set_scripted_anim_seat_offset(p0: Entity, p1: f32) {
    invoke(0xD9020AF1FD9C13AF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::SPAWNPOINTS_CANCEL_SEARCH` — Native ID `0x6B8D5607011B5ABA` (`corroborated`).
///
/// - FiveM Lua alias: `SpawnpointsCancelSearch`
/// - C++ signature: `void SPAWNPOINTS_CANCEL_SEARCH()`
#[doc(alias = "SPAWNPOINTS_CANCEL_SEARCH")]
#[doc(alias = "SpawnpointsCancelSearch")]
#[inline]
pub fn spawnpoints_cancel_search() {
    invoke(0x6B8D5607011B5ABA, |_| {})
}

/// `PED::SPAWNPOINTS_GET_NUM_SEARCH_RESULTS` — Native ID `0x73BB503D59CA3EE4` (`corroborated`).
///
/// - FiveM Lua alias: `SpawnpointsGetNumSearchResults`
/// - C++ signature: `int SPAWNPOINTS_GET_NUM_SEARCH_RESULTS()`
#[doc(alias = "SPAWNPOINTS_GET_NUM_SEARCH_RESULTS")]
#[doc(alias = "SpawnpointsGetNumSearchResults")]
#[inline]
pub fn spawnpoints_get_num_search_results() -> i32 {
    invoke(0x73BB503D59CA3EE4, |_| {})
}

/// `PED::SPAWNPOINTS_GET_SEARCH_RESULT` — Native ID `0x380A916FD7F381C5` (`corroborated`).
///
/// - FiveM Lua alias: `SpawnpointsGetSearchResult`
/// - C++ signature: `void SPAWNPOINTS_GET_SEARCH_RESULT(int p0, Any p1, Any p2, Any p3)`
#[doc(alias = "SPAWNPOINTS_GET_SEARCH_RESULT")]
#[doc(alias = "SpawnpointsGetSearchResult")]
#[inline]
pub fn spawnpoints_get_search_result(p0: i32, p1: Any, p2: Any, p3: Any) {
    invoke(0x380A916FD7F381C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::SPAWNPOINTS_IS_SEARCH_ACTIVE` — Native ID `0x69FFE0A1C398AF96` (`corroborated`).
///
/// - FiveM Lua alias: `SpawnpointsIsSearchActive`
/// - C++ signature: `BOOL SPAWNPOINTS_IS_SEARCH_ACTIVE()`
#[doc(alias = "SPAWNPOINTS_IS_SEARCH_ACTIVE")]
#[doc(alias = "SpawnpointsIsSearchActive")]
#[inline]
pub fn spawnpoints_is_search_active() -> bool {
    invoke(0x69FFE0A1C398AF96, |_| {})
}

/// `PED::SPAWNPOINTS_IS_SEARCH_COMPLETE` — Native ID `0xCD5AC2445A790414` (`corroborated`).
///
/// - FiveM Lua alias: `SpawnpointsIsSearchComplete`
/// - C++ signature: `BOOL SPAWNPOINTS_IS_SEARCH_COMPLETE()`
#[doc(alias = "SPAWNPOINTS_IS_SEARCH_COMPLETE")]
#[doc(alias = "SpawnpointsIsSearchComplete")]
#[inline]
pub fn spawnpoints_is_search_complete() -> bool {
    invoke(0xCD5AC2445A790414, |_| {})
}

/// `PED::SPAWNPOINTS_IS_SEARCH_FAILED` — Native ID `0x57F5E86D0BBA2172` (`corroborated`).
///
/// - FiveM Lua alias: `SpawnpointsIsSearchFailed`
/// - C++ signature: `BOOL SPAWNPOINTS_IS_SEARCH_FAILED()`
#[doc(alias = "SPAWNPOINTS_IS_SEARCH_FAILED")]
#[doc(alias = "SpawnpointsIsSearchFailed")]
#[inline]
pub fn spawnpoints_is_search_failed() -> bool {
    invoke(0x57F5E86D0BBA2172, |_| {})
}

/// `PED::SPAWNPOINTS_START_SEARCH` — Native ID `0x6F52AD9BD206FC73` (`corroborated`).
///
/// - FiveM Lua alias: `SpawnpointsStartSearch`
/// - C++ signature: `void SPAWNPOINTS_START_SEARCH(Vector3 p0, float p1, float p2, int p3, float p4, int p5, float p6, float p7)`
#[doc(alias = "SPAWNPOINTS_START_SEARCH")]
#[doc(alias = "SpawnpointsStartSearch")]
#[inline]
pub fn spawnpoints_start_search(p0: Vector3, p1: f32, p2: f32, p3: i32, p4: f32, p5: i32, p6: f32, p7: f32) {
    invoke(0x6F52AD9BD206FC73, |args| {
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

/// `PED::TIME_SINCE_PED_LAST_SHOT` — Native ID `0x38D4FA96D7A2C93A` (`corroborated`).
///
/// - FiveM Lua alias: `TimeSincePedLastShot`
/// - C++ signature: `float TIME_SINCE_PED_LAST_SHOT(Entity p0)`
#[doc(alias = "TIME_SINCE_PED_LAST_SHOT")]
#[doc(alias = "TimeSincePedLastShot")]
#[inline]
pub fn time_since_ped_last_shot(p0: Entity) -> f32 {
    invoke(0x38D4FA96D7A2C93A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::VI_CREATE_PED_ASYNC` — Native ID `0x84FAC91ED5FE7B56` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViCreatePedAsync`
/// - C++ signature: `Any VI_CREATE_PED_ASYNC(Any p0, Vector3 p1, float p2, BOOL p3, BOOL p4, BOOL p5, Any p6, Any p7, int p8, BOOL p9, Entity p10, int p11)`
#[doc(alias = "VI_CREATE_PED_ASYNC")]
#[doc(alias = "ViCreatePedAsync")]
#[inline]
pub fn vi_create_ped_async(p0: Any, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: bool, p6: Any, p7: Any, p8: i32, p9: bool, p10: Entity, p11: i32) -> Any {
    invoke(0x84FAC91ED5FE7B56, |args| {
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

/// `PED::VI_GET_PED_VITAL` — Native ID `0x8A0D044446E8FB87` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetPedVital`
/// - C++ signature: `float VI_GET_PED_VITAL(Entity p0, int p1)`
#[doc(alias = "VI_GET_PED_VITAL")]
#[doc(alias = "ViGetPedVital")]
#[inline]
pub fn vi_get_ped_vital(p0: Entity, p1: i32) -> f32 {
    invoke(0x8A0D044446E8FB87, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::VI_GET_PED_VITAL_MAX` — Native ID `0x9B2B5774602469A3` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetPedVitalMax`
/// - C++ signature: `float VI_GET_PED_VITAL_MAX(Entity p0, int p1)`
#[doc(alias = "VI_GET_PED_VITAL_MAX")]
#[doc(alias = "ViGetPedVitalMax")]
#[inline]
pub fn vi_get_ped_vital_max(p0: Entity, p1: i32) -> f32 {
    invoke(0x9B2B5774602469A3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::VI_IS_PED_USABLE` — Native ID `0x2E7315027B8AAD03` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViIsPedUsable`
/// - C++ signature: `BOOL VI_IS_PED_USABLE(Entity p0, int p1)`
#[doc(alias = "VI_IS_PED_USABLE")]
#[doc(alias = "ViIsPedUsable")]
#[inline]
pub fn vi_is_ped_usable(p0: Entity, p1: i32) -> bool {
    invoke(0x2E7315027B8AAD03, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::VI_SET_PED_VITAL` — Native ID `0xC3357AF4A6E5DEC9` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViSetPedVital`
/// - C++ signature: `void VI_SET_PED_VITAL(Entity p0, float p1, int p2)`
#[doc(alias = "VI_SET_PED_VITAL")]
#[doc(alias = "ViSetPedVital")]
#[inline]
pub fn vi_set_ped_vital(p0: Entity, p1: f32, p2: i32) {
    invoke(0xC3357AF4A6E5DEC9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::WAS_PED_KILLED_BY_STEALTH` — Native ID `0x588E4FFF067FF55E` (`corroborated`).
///
/// - FiveM Lua alias: `WasPedKilledByStealth`
/// - C++ signature: `BOOL WAS_PED_KILLED_BY_STEALTH(Entity p0)`
#[doc(alias = "WAS_PED_KILLED_BY_STEALTH")]
#[doc(alias = "WasPedKilledByStealth")]
#[inline]
pub fn was_ped_killed_by_stealth(p0: Entity) -> bool {
    invoke(0x588E4FFF067FF55E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::WAS_PED_KILLED_BY_TAKEDOWN` — Native ID `0xC638CB8380F71D9F` (`corroborated`).
///
/// - FiveM Lua alias: `WasPedKilledByTakedown`
/// - C++ signature: `BOOL WAS_PED_KILLED_BY_TAKEDOWN(Entity p0)`
#[doc(alias = "WAS_PED_KILLED_BY_TAKEDOWN")]
#[doc(alias = "WasPedKilledByTakedown")]
#[inline]
pub fn was_ped_killed_by_takedown(p0: Entity) -> bool {
    invoke(0xC638CB8380F71D9F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::WAS_PED_KNOCKED_OUT` — Native ID `0x153112DE9E89808C` (`corroborated`).
///
/// - FiveM Lua alias: `WasPedKnockedOut`
/// - C++ signature: `BOOL WAS_PED_KNOCKED_OUT(Entity p0)`
#[doc(alias = "WAS_PED_KNOCKED_OUT")]
#[doc(alias = "WasPedKnockedOut")]
#[inline]
pub fn was_ped_knocked_out(p0: Entity) -> bool {
    invoke(0x153112DE9E89808C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::WAS_PED_SKELETON_UPDATED` — Native ID `0x1F007AA6EE4B663E` (`corroborated`).
///
/// - FiveM Lua alias: `WasPedSkeletonUpdated`
/// - C++ signature: `BOOL WAS_PED_SKELETON_UPDATED(Entity p0)`
#[doc(alias = "WAS_PED_SKELETON_UPDATED")]
#[doc(alias = "WasPedSkeletonUpdated")]
#[inline]
pub fn was_ped_skeleton_updated(p0: Entity) -> bool {
    invoke(0x1F007AA6EE4B663E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x00B9ADCF9CDA1D8F` — Native ID `0x00B9ADCF9CDA1D8F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x00B9ADCF9CDA1D8F`
/// - C++ signature: `void _0x00B9ADCF9CDA1D8F(Entity p0, BOOL p1)`
#[doc(alias = "_0x00B9ADCF9CDA1D8F")]
#[doc(alias = "N_0x00B9ADCF9CDA1D8F")]
#[inline]
pub fn _0x00b9adcf9cda1d8f(p0: Entity, p1: bool) {
    invoke(0x00B9ADCF9CDA1D8F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x02A77F5F1904E205` — Native ID `0x02A77F5F1904E205` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x02A77F5F1904E205`
/// - C++ signature: `void _0x02A77F5F1904E205()`
#[doc(alias = "_0x02A77F5F1904E205")]
#[doc(alias = "N_0x02A77F5F1904E205")]
#[inline]
pub fn _0x02a77f5f1904e205() {
    invoke(0x02A77F5F1904E205, |_| {})
}

/// `PED::_0x0309AB028BDB9FDC` — Native ID `0x0309AB028BDB9FDC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0309AB028BDB9FDC`
/// - C++ signature: `void _0x0309AB028BDB9FDC(Entity p0, BOOL p1)`
#[doc(alias = "_0x0309AB028BDB9FDC")]
#[doc(alias = "N_0x0309AB028BDB9FDC")]
#[inline]
pub fn _0x0309ab028bdb9fdc(p0: Entity, p1: bool) {
    invoke(0x0309AB028BDB9FDC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x04446F6A2A65B4B4` — Native ID `0x04446F6A2A65B4B4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x04446F6A2A65B4B4`
/// - C++ signature: `BOOL _0x04446F6A2A65B4B4(Entity p0, int p1)`
#[doc(alias = "_0x04446F6A2A65B4B4")]
#[doc(alias = "N_0x04446F6A2A65B4B4")]
#[inline]
pub fn _0x04446f6a2a65b4b4(p0: Entity, p1: i32) -> bool {
    invoke(0x04446F6A2A65B4B4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x047A20AA90AD25A6` — Native ID `0x047A20AA90AD25A6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x047A20AA90AD25A6`
/// - C++ signature: `BOOL _0x047A20AA90AD25A6(Entity p0, int p1)`
#[doc(alias = "_0x047A20AA90AD25A6")]
#[doc(alias = "N_0x047A20AA90AD25A6")]
#[inline]
pub fn _0x047a20aa90ad25a6(p0: Entity, p1: i32) -> bool {
    invoke(0x047A20AA90AD25A6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x0565F19B487129C6` — Native ID `0x0565F19B487129C6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0565F19B487129C6`
/// - C++ signature: `Any _0x0565F19B487129C6(int p0, Vector3 p1, float p2, BOOL p3, BOOL p4, BOOL p5, Any p6, BOOL p7, float p8, Any p9, int p10)`
#[doc(alias = "_0x0565F19B487129C6")]
#[doc(alias = "N_0x0565F19B487129C6")]
#[inline]
pub fn _0x0565f19b487129c6(p0: i32, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: bool, p6: Any, p7: bool, p8: f32, p9: Any, p10: i32) -> Any {
    invoke(0x0565F19B487129C6, |args| {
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
    })
}

/// `PED::_0x06270AD55E098FD2` — Native ID `0x06270AD55E098FD2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x06270AD55E098FD2`
/// - C++ signature: `void _0x06270AD55E098FD2(Hash p0)`
#[doc(alias = "_0x06270AD55E098FD2")]
#[doc(alias = "N_0x06270AD55E098FD2")]
#[inline]
pub fn _0x06270ad55e098fd2(p0: Hash) {
    invoke(0x06270AD55E098FD2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x0743EC0CBF36EAA5` — Native ID `0x0743EC0CBF36EAA5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0743EC0CBF36EAA5`
/// - C++ signature: `BOOL _0x0743EC0CBF36EAA5(Entity p0)`
#[doc(alias = "_0x0743EC0CBF36EAA5")]
#[doc(alias = "N_0x0743EC0CBF36EAA5")]
#[inline]
pub fn _0x0743ec0cbf36eaa5(p0: Entity) -> bool {
    invoke(0x0743EC0CBF36EAA5, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x07451A88ADFCFC70` — Native ID `0x07451A88ADFCFC70` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x07451A88ADFCFC70`
/// - C++ signature: `BOOL _0x07451A88ADFCFC70(Entity p0, int p1, int p2)`
#[doc(alias = "_0x07451A88ADFCFC70")]
#[doc(alias = "N_0x07451A88ADFCFC70")]
#[inline]
pub fn _0x07451a88adfcfc70(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x07451A88ADFCFC70, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x07956039D15A7F34` — Native ID `0x07956039D15A7F34` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x07956039D15A7F34`
/// - C++ signature: `void _0x07956039D15A7F34(Entity p0)`
#[doc(alias = "_0x07956039D15A7F34")]
#[doc(alias = "N_0x07956039D15A7F34")]
#[inline]
pub fn _0x07956039d15a7f34(p0: Entity) {
    invoke(0x07956039D15A7F34, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x07C52E35B40B2BFB` — Native ID `0x07C52E35B40B2BFB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x07C52E35B40B2BFB`
/// - C++ signature: `void _0x07C52E35B40B2BFB(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x07C52E35B40B2BFB")]
#[doc(alias = "N_0x07C52E35B40B2BFB")]
#[inline]
pub fn _0x07c52e35b40b2bfb(p0: Entity, p1: i32, p2: bool) {
    invoke(0x07C52E35B40B2BFB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x082EBA7007218EAB` — Native ID `0x082EBA7007218EAB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x082EBA7007218EAB`
/// - C++ signature: `Entity _0x082EBA7007218EAB(Entity p0)`
#[doc(alias = "_0x082EBA7007218EAB")]
#[doc(alias = "N_0x082EBA7007218EAB")]
#[inline]
pub fn _0x082eba7007218eab(p0: Entity) -> Entity {
    invoke(0x082EBA7007218EAB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x086F818A033CB95F` — Native ID `0x086F818A033CB95F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x086F818A033CB95F`
/// - C++ signature: `float _0x086F818A033CB95F(Entity p0)`
#[doc(alias = "_0x086F818A033CB95F")]
#[doc(alias = "N_0x086F818A033CB95F")]
#[inline]
pub fn _0x086f818a033cb95f(p0: Entity) -> f32 {
    invoke(0x086F818A033CB95F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x08ADEC6B6C8DF312` — Native ID `0x08ADEC6B6C8DF312` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x08ADEC6B6C8DF312`
/// - C++ signature: `void _0x08ADEC6B6C8DF312(Entity p0, BOOL p1)`
#[doc(alias = "_0x08ADEC6B6C8DF312")]
#[doc(alias = "N_0x08ADEC6B6C8DF312")]
#[inline]
pub fn _0x08adec6b6c8df312(p0: Entity, p1: bool) {
    invoke(0x08ADEC6B6C8DF312, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x09A6B5209290F4AF` — Native ID `0x09A6B5209290F4AF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x09A6B5209290F4AF`
/// - C++ signature: `Entity _0x09A6B5209290F4AF(Any p0)`
#[doc(alias = "_0x09A6B5209290F4AF")]
#[doc(alias = "N_0x09A6B5209290F4AF")]
#[inline]
pub fn _0x09a6b5209290f4af(p0: Any) -> Entity {
    invoke(0x09A6B5209290F4AF, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x0A6AED2813CDC146` — Native ID `0x0A6AED2813CDC146` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0A6AED2813CDC146`
/// - C++ signature: `Hash _0x0A6AED2813CDC146(Entity p0)`
#[doc(alias = "_0x0A6AED2813CDC146")]
#[doc(alias = "N_0x0A6AED2813CDC146")]
#[inline]
pub fn _0x0a6aed2813cdc146(p0: Entity) -> Hash {
    invoke(0x0A6AED2813CDC146, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x0A7E1E76CA3769B7` — Native ID `0x0A7E1E76CA3769B7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0A7E1E76CA3769B7`
/// - C++ signature: `void _0x0A7E1E76CA3769B7(int p0)`
#[doc(alias = "_0x0A7E1E76CA3769B7")]
#[doc(alias = "N_0x0A7E1E76CA3769B7")]
#[inline]
pub fn _0x0a7e1e76ca3769b7(p0: i32) {
    invoke(0x0A7E1E76CA3769B7, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x0AAD7B58C8BA092A` — Native ID `0x0AAD7B58C8BA092A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0AAD7B58C8BA092A`
/// - C++ signature: `void _0x0AAD7B58C8BA092A(int p0)`
#[doc(alias = "_0x0AAD7B58C8BA092A")]
#[doc(alias = "N_0x0AAD7B58C8BA092A")]
#[inline]
pub fn _0x0aad7b58c8ba092a(p0: i32) {
    invoke(0x0AAD7B58C8BA092A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x0B0B2E48F90A640D` — Native ID `0x0B0B2E48F90A640D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0B0B2E48F90A640D`
/// - C++ signature: `void _0x0B0B2E48F90A640D(Entity p0, int p1)`
#[doc(alias = "_0x0B0B2E48F90A640D")]
#[doc(alias = "N_0x0B0B2E48F90A640D")]
#[inline]
pub fn _0x0b0b2e48f90a640d(p0: Entity, p1: i32) {
    invoke(0x0B0B2E48F90A640D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x0B8F0D65765931F0` — Native ID `0x0B8F0D65765931F0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0B8F0D65765931F0`
/// - C++ signature: `void _0x0B8F0D65765931F0(int p0)`
#[doc(alias = "_0x0B8F0D65765931F0")]
#[doc(alias = "N_0x0B8F0D65765931F0")]
#[inline]
pub fn _0x0b8f0d65765931f0(p0: i32) {
    invoke(0x0B8F0D65765931F0, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x0C6A7F2CD96BA89A` — Native ID `0x0C6A7F2CD96BA89A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0C6A7F2CD96BA89A`
/// - C++ signature: `void _0x0C6A7F2CD96BA89A(Entity p0, Any p1)`
#[doc(alias = "_0x0C6A7F2CD96BA89A")]
#[doc(alias = "N_0x0C6A7F2CD96BA89A")]
#[inline]
pub fn _0x0c6a7f2cd96ba89a(p0: Entity, p1: Any) {
    invoke(0x0C6A7F2CD96BA89A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x0CB02CC860BE597F` — Native ID `0x0CB02CC860BE597F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0CB02CC860BE597F`
/// - C++ signature: `void _0x0CB02CC860BE597F(Entity p0)`
#[doc(alias = "_0x0CB02CC860BE597F")]
#[doc(alias = "N_0x0CB02CC860BE597F")]
#[inline]
pub fn _0x0cb02cc860be597f(p0: Entity) {
    invoke(0x0CB02CC860BE597F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x0D0B08D30A857C71` — Native ID `0x0D0B08D30A857C71` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0D0B08D30A857C71`
/// - C++ signature: `float _0x0D0B08D30A857C71(Entity p0)`
#[doc(alias = "_0x0D0B08D30A857C71")]
#[doc(alias = "N_0x0D0B08D30A857C71")]
#[inline]
pub fn _0x0d0b08d30a857c71(p0: Entity) -> f32 {
    invoke(0x0D0B08D30A857C71, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x10128FD6A87EE4A5` — Native ID `0x10128FD6A87EE4A5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x10128FD6A87EE4A5`
/// - C++ signature: `void _0x10128FD6A87EE4A5(Entity p0, float p1)`
#[doc(alias = "_0x10128FD6A87EE4A5")]
#[doc(alias = "N_0x10128FD6A87EE4A5")]
#[inline]
pub fn _0x10128fd6a87ee4a5(p0: Entity, p1: f32) {
    invoke(0x10128FD6A87EE4A5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x103436A0113B31BA` — Native ID `0x103436A0113B31BA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x103436A0113B31BA`
/// - C++ signature: `BOOL _0x103436A0113B31BA(Entity p0, int p1)`
#[doc(alias = "_0x103436A0113B31BA")]
#[doc(alias = "N_0x103436A0113B31BA")]
#[inline]
pub fn _0x103436a0113b31ba(p0: Entity, p1: i32) -> bool {
    invoke(0x103436A0113B31BA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x10D1FB2EFD7EC52E` — Native ID `0x10D1FB2EFD7EC52E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x10D1FB2EFD7EC52E`
/// - C++ signature: `BOOL _0x10D1FB2EFD7EC52E(Entity p0, BOOL p1)`
#[doc(alias = "_0x10D1FB2EFD7EC52E")]
#[doc(alias = "N_0x10D1FB2EFD7EC52E")]
#[inline]
pub fn _0x10d1fb2efd7ec52e(p0: Entity, p1: bool) -> bool {
    invoke(0x10D1FB2EFD7EC52E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x11DFF31D77ECA3F6` — Native ID `0x11DFF31D77ECA3F6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x11DFF31D77ECA3F6`
/// - C++ signature: `void _0x11DFF31D77ECA3F6(int p0)`
#[doc(alias = "_0x11DFF31D77ECA3F6")]
#[doc(alias = "N_0x11DFF31D77ECA3F6")]
#[inline]
pub fn _0x11dff31d77eca3f6(p0: i32) {
    invoke(0x11DFF31D77ECA3F6, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x11F9F41C1A1C8E20` — Native ID `0x11F9F41C1A1C8E20` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x11F9F41C1A1C8E20`
/// - C++ signature: `void _0x11F9F41C1A1C8E20(Entity p0)`
#[doc(alias = "_0x11F9F41C1A1C8E20")]
#[doc(alias = "N_0x11F9F41C1A1C8E20")]
#[inline]
pub fn _0x11f9f41c1a1c8e20(p0: Entity) {
    invoke(0x11F9F41C1A1C8E20, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x12D28EC456982957` — Native ID `0x12D28EC456982957` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x12D28EC456982957`
/// - C++ signature: `void _0x12D28EC456982957(Entity p0, BOOL p1)`
#[doc(alias = "_0x12D28EC456982957")]
#[doc(alias = "N_0x12D28EC456982957")]
#[inline]
pub fn _0x12d28ec456982957(p0: Entity, p1: bool) {
    invoke(0x12D28EC456982957, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x13CB5954F167AFCE` — Native ID `0x13CB5954F167AFCE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x13CB5954F167AFCE`
/// - C++ signature: `void _0x13CB5954F167AFCE(Entity p0, int p1, Entity p2, float p3)`
#[doc(alias = "_0x13CB5954F167AFCE")]
#[doc(alias = "N_0x13CB5954F167AFCE")]
#[inline]
pub fn _0x13cb5954f167afce(p0: Entity, p1: i32, p2: Entity, p3: f32) {
    invoke(0x13CB5954F167AFCE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0x13EF4B1E67AE2185` — Native ID `0x13EF4B1E67AE2185` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x13EF4B1E67AE2185`
/// - C++ signature: `void _0x13EF4B1E67AE2185(Vector3 p0, float p1, BOOL p2, BOOL p3, BOOL p4)`
#[doc(alias = "_0x13EF4B1E67AE2185")]
#[doc(alias = "N_0x13EF4B1E67AE2185")]
#[inline]
pub fn _0x13ef4b1e67ae2185(p0: Vector3, p1: f32, p2: bool, p3: bool, p4: bool) {
    invoke(0x13EF4B1E67AE2185, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::_0x14F8F79AA4FE3262` — Native ID `0x14F8F79AA4FE3262` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x14F8F79AA4FE3262`
/// - C++ signature: `float _0x14F8F79AA4FE3262(Entity p0)`
#[doc(alias = "_0x14F8F79AA4FE3262")]
#[doc(alias = "N_0x14F8F79AA4FE3262")]
#[inline]
pub fn _0x14f8f79aa4fe3262(p0: Entity) -> f32 {
    invoke(0x14F8F79AA4FE3262, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x150500A642E44E63` — Native ID `0x150500A642E44E63` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x150500A642E44E63`
/// - C++ signature: `void _0x150500A642E44E63(Entity p0, float p1, float p2)`
#[doc(alias = "_0x150500A642E44E63")]
#[doc(alias = "N_0x150500A642E44E63")]
#[inline]
pub fn _0x150500a642e44e63(p0: Entity, p1: f32, p2: f32) {
    invoke(0x150500A642E44E63, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x15D53BB6A6385290` — Native ID `0x15D53BB6A6385290` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x15D53BB6A6385290`
/// - C++ signature: `void _0x15D53BB6A6385290(Entity p0, Vector3 p1)`
#[doc(alias = "_0x15D53BB6A6385290")]
#[doc(alias = "N_0x15D53BB6A6385290")]
#[inline]
pub fn _0x15d53bb6a6385290(p0: Entity, p1: Vector3) {
    invoke(0x15D53BB6A6385290, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x15E6BC7F1F299128` — Native ID `0x15E6BC7F1F299128` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x15E6BC7F1F299128`
/// - C++ signature: `BOOL _0x15E6BC7F1F299128(Entity p0)`
#[doc(alias = "_0x15E6BC7F1F299128")]
#[doc(alias = "N_0x15E6BC7F1F299128")]
#[inline]
pub fn _0x15e6bc7f1f299128(p0: Entity) -> bool {
    invoke(0x15E6BC7F1F299128, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x1634B203627201D2` — Native ID `0x1634B203627201D2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1634B203627201D2`
/// - C++ signature: `void _0x1634B203627201D2(Entity p0)`
#[doc(alias = "_0x1634B203627201D2")]
#[doc(alias = "N_0x1634B203627201D2")]
#[inline]
pub fn _0x1634b203627201d2(p0: Entity) {
    invoke(0x1634B203627201D2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x17E214FB5D7EA2AD` — Native ID `0x17E214FB5D7EA2AD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x17E214FB5D7EA2AD`
/// - C++ signature: `void _0x17E214FB5D7EA2AD(Entity p0)`
#[doc(alias = "_0x17E214FB5D7EA2AD")]
#[doc(alias = "N_0x17E214FB5D7EA2AD")]
#[inline]
pub fn _0x17e214fb5d7ea2ad(p0: Entity) {
    invoke(0x17E214FB5D7EA2AD, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x1A1EA23ED253F291` — Native ID `0x1A1EA23ED253F291` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1A1EA23ED253F291`
/// - C++ signature: `Entity _0x1A1EA23ED253F291(Entity p0, Any p1)`
#[doc(alias = "_0x1A1EA23ED253F291")]
#[doc(alias = "N_0x1A1EA23ED253F291")]
#[inline]
pub fn _0x1a1ea23ed253f291(p0: Entity, p1: Any) -> Entity {
    invoke(0x1A1EA23ED253F291, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x1BA2B3436D1E15B6` — Native ID `0x1BA2B3436D1E15B6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1BA2B3436D1E15B6`
/// - C++ signature: `Entity _0x1BA2B3436D1E15B6()`
#[doc(alias = "_0x1BA2B3436D1E15B6")]
#[doc(alias = "N_0x1BA2B3436D1E15B6")]
#[inline]
pub fn _0x1ba2b3436d1e15b6() -> Entity {
    invoke(0x1BA2B3436D1E15B6, |_| {})
}

/// `PED::_0x1CE39AED1B36A1F5` — Native ID `0x1CE39AED1B36A1F5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1CE39AED1B36A1F5`
/// - C++ signature: `void _0x1CE39AED1B36A1F5(Entity p0, Entity p1)`
#[doc(alias = "_0x1CE39AED1B36A1F5")]
#[doc(alias = "N_0x1CE39AED1B36A1F5")]
#[inline]
pub fn _0x1ce39aed1b36a1f5(p0: Entity, p1: Entity) {
    invoke(0x1CE39AED1B36A1F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x1E9DC3DD4AF70C88` — Native ID `0x1E9DC3DD4AF70C88` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1E9DC3DD4AF70C88`
/// - C++ signature: `void _0x1E9DC3DD4AF70C88(Entity p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x1E9DC3DD4AF70C88")]
#[doc(alias = "N_0x1E9DC3DD4AF70C88")]
#[inline]
pub fn _0x1e9dc3dd4af70c88(p0: Entity, p1: i32, p2: bool, p3: bool) {
    invoke(0x1E9DC3DD4AF70C88, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0x1EA21DD31BB8EA95` — Native ID `0x1EA21DD31BB8EA95` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1EA21DD31BB8EA95`
/// - C++ signature: `void _0x1EA21DD31BB8EA95(Entity p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x1EA21DD31BB8EA95")]
#[doc(alias = "N_0x1EA21DD31BB8EA95")]
#[inline]
pub fn _0x1ea21dd31bb8ea95(p0: Entity, p1: i32, p2: bool, p3: bool) {
    invoke(0x1EA21DD31BB8EA95, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0x213B0A1D34B279B2` — Native ID `0x213B0A1D34B279B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x213B0A1D34B279B2`
/// - C++ signature: `void _0x213B0A1D34B279B2(Entity p0)`
#[doc(alias = "_0x213B0A1D34B279B2")]
#[doc(alias = "N_0x213B0A1D34B279B2")]
#[inline]
pub fn _0x213b0a1d34b279b2(p0: Entity) {
    invoke(0x213B0A1D34B279B2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x220270C5B0DFC3A8` — Native ID `0x220270C5B0DFC3A8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x220270C5B0DFC3A8`
/// - C++ signature: `void _0x220270C5B0DFC3A8(Entity p0, BOOL p1)`
#[doc(alias = "_0x220270C5B0DFC3A8")]
#[doc(alias = "N_0x220270C5B0DFC3A8")]
#[inline]
pub fn _0x220270c5b0dfc3a8(p0: Entity, p1: bool) {
    invoke(0x220270C5B0DFC3A8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x239BA7AE13BF1BFB` — Native ID `0x239BA7AE13BF1BFB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x239BA7AE13BF1BFB`
/// - C++ signature: `float _0x239BA7AE13BF1BFB(Entity p0)`
#[doc(alias = "_0x239BA7AE13BF1BFB")]
#[doc(alias = "N_0x239BA7AE13BF1BFB")]
#[inline]
pub fn _0x239ba7ae13bf1bfb(p0: Entity) -> f32 {
    invoke(0x239BA7AE13BF1BFB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x23E1FA79050558B9` — Native ID `0x23E1FA79050558B9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x23E1FA79050558B9`
/// - C++ signature: `Entity _0x23E1FA79050558B9()`
#[doc(alias = "_0x23E1FA79050558B9")]
#[doc(alias = "N_0x23E1FA79050558B9")]
#[inline]
pub fn _0x23e1fa79050558b9() -> Entity {
    invoke(0x23E1FA79050558B9, |_| {})
}

/// `PED::_0x249E9AA3C3874C8E` — Native ID `0x249E9AA3C3874C8E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x249E9AA3C3874C8E`
/// - C++ signature: `BOOL _0x249E9AA3C3874C8E(Entity p0, int p1)`
#[doc(alias = "_0x249E9AA3C3874C8E")]
#[doc(alias = "N_0x249E9AA3C3874C8E")]
#[inline]
pub fn _0x249e9aa3c3874c8e(p0: Entity, p1: i32) -> bool {
    invoke(0x249E9AA3C3874C8E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x24A8C3D71998EF09` — Native ID `0x24A8C3D71998EF09` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x24A8C3D71998EF09`
/// - C++ signature: `BOOL _0x24A8C3D71998EF09(Entity p0, int p1)`
#[doc(alias = "_0x24A8C3D71998EF09")]
#[doc(alias = "N_0x24A8C3D71998EF09")]
#[inline]
pub fn _0x24a8c3d71998ef09(p0: Entity, p1: i32) -> bool {
    invoke(0x24A8C3D71998EF09, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x25561F473062A7F5` — Native ID `0x25561F473062A7F5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x25561F473062A7F5`
/// - C++ signature: `BOOL _0x25561F473062A7F5(Entity p0, int p1)`
#[doc(alias = "_0x25561F473062A7F5")]
#[doc(alias = "N_0x25561F473062A7F5")]
#[inline]
pub fn _0x25561f473062a7f5(p0: Entity, p1: i32) -> bool {
    invoke(0x25561F473062A7F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x25AB50A437E9F166` — Native ID `0x25AB50A437E9F166` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x25AB50A437E9F166`
/// - C++ signature: `void _0x25AB50A437E9F166(Entity p0)`
#[doc(alias = "_0x25AB50A437E9F166")]
#[doc(alias = "N_0x25AB50A437E9F166")]
#[inline]
pub fn _0x25ab50a437e9f166(p0: Entity) {
    invoke(0x25AB50A437E9F166, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x25E96F6F9C85BA19` — Native ID `0x25E96F6F9C85BA19` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x25E96F6F9C85BA19`
/// - C++ signature: `float _0x25E96F6F9C85BA19(Entity p0)`
#[doc(alias = "_0x25E96F6F9C85BA19")]
#[doc(alias = "N_0x25E96F6F9C85BA19")]
#[inline]
pub fn _0x25e96f6f9c85ba19(p0: Entity) -> f32 {
    invoke(0x25E96F6F9C85BA19, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x26786801348803FD` — Native ID `0x26786801348803FD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x26786801348803FD`
/// - C++ signature: `void _0x26786801348803FD()`
#[doc(alias = "_0x26786801348803FD")]
#[doc(alias = "N_0x26786801348803FD")]
#[inline]
pub fn _0x26786801348803fd() {
    invoke(0x26786801348803FD, |_| {})
}

/// `PED::_0x2753BEA2BB08AA07` — Native ID `0x2753BEA2BB08AA07` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2753BEA2BB08AA07`
/// - C++ signature: `void _0x2753BEA2BB08AA07(Entity p0, BOOL p1)`
#[doc(alias = "_0x2753BEA2BB08AA07")]
#[doc(alias = "N_0x2753BEA2BB08AA07")]
#[inline]
pub fn _0x2753bea2bb08aa07(p0: Entity, p1: bool) {
    invoke(0x2753BEA2BB08AA07, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x2769FFACB6A9A4A5` — Native ID `0x2769FFACB6A9A4A5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2769FFACB6A9A4A5`
/// - C++ signature: `void _0x2769FFACB6A9A4A5(Entity p0, int p1, int p2, BOOL p3)`
#[doc(alias = "_0x2769FFACB6A9A4A5")]
#[doc(alias = "N_0x2769FFACB6A9A4A5")]
#[inline]
pub fn _0x2769ffacb6a9a4a5(p0: Entity, p1: i32, p2: i32, p3: bool) {
    invoke(0x2769FFACB6A9A4A5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0x27BE6103257184C7` — Native ID `0x27BE6103257184C7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x27BE6103257184C7`
/// - C++ signature: `void _0x27BE6103257184C7(Entity p0, int p1)`
#[doc(alias = "_0x27BE6103257184C7")]
#[doc(alias = "N_0x27BE6103257184C7")]
#[inline]
pub fn _0x27be6103257184c7(p0: Entity, p1: i32) {
    invoke(0x27BE6103257184C7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x281F2AEA2300C516` — Native ID `0x281F2AEA2300C516` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x281F2AEA2300C516`
/// - C++ signature: `void _0x281F2AEA2300C516(float p0)`
#[doc(alias = "_0x281F2AEA2300C516")]
#[doc(alias = "N_0x281F2AEA2300C516")]
#[inline]
pub fn _0x281f2aea2300c516(p0: f32) {
    invoke(0x281F2AEA2300C516, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x2871A7B6560A108E` — Native ID `0x2871A7B6560A108E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2871A7B6560A108E`
/// - C++ signature: `Any _0x2871A7B6560A108E(int p0, Vector3 p1, float p2, BOOL p3, BOOL p4, BOOL p5, Any p6, BOOL p7, float p8, Any p9, int p10)`
#[doc(alias = "_0x2871A7B6560A108E")]
#[doc(alias = "N_0x2871A7B6560A108E")]
#[inline]
pub fn _0x2871a7b6560a108e(p0: i32, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: bool, p6: Any, p7: bool, p8: f32, p9: Any, p10: i32) -> Any {
    invoke(0x2871A7B6560A108E, |args| {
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
    })
}

/// `PED::_0x28911C5889C05756` — Native ID `0x28911C5889C05756` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x28911C5889C05756`
/// - C++ signature: `float _0x28911C5889C05756(Entity p0)`
#[doc(alias = "_0x28911C5889C05756")]
#[doc(alias = "N_0x28911C5889C05756")]
#[inline]
pub fn _0x28911c5889c05756(p0: Entity) -> f32 {
    invoke(0x28911C5889C05756, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x28F4896160DE2579` — Native ID `0x28F4896160DE2579` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x28F4896160DE2579`
/// - C++ signature: `void _0x28F4896160DE2579(Entity p0, Entity p1)`
#[doc(alias = "_0x28F4896160DE2579")]
#[doc(alias = "N_0x28F4896160DE2579")]
#[inline]
pub fn _0x28f4896160de2579(p0: Entity, p1: Entity) {
    invoke(0x28F4896160DE2579, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x2A14D691EE772826` — Native ID `0x2A14D691EE772826` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2A14D691EE772826`
/// - C++ signature: `void _0x2A14D691EE772826(Entity p0, int p1)`
#[doc(alias = "_0x2A14D691EE772826")]
#[doc(alias = "N_0x2A14D691EE772826")]
#[inline]
pub fn _0x2a14d691ee772826(p0: Entity, p1: i32) {
    invoke(0x2A14D691EE772826, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x2B125D88CA7D6825` — Native ID `0x2B125D88CA7D6825` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2B125D88CA7D6825`
/// - C++ signature: `void _0x2B125D88CA7D6825(Entity p0)`
#[doc(alias = "_0x2B125D88CA7D6825")]
#[doc(alias = "N_0x2B125D88CA7D6825")]
#[inline]
pub fn _0x2b125d88ca7d6825(p0: Entity) {
    invoke(0x2B125D88CA7D6825, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x2C5522121E4C41F8` — Native ID `0x2C5522121E4C41F8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2C5522121E4C41F8`
/// - C++ signature: `void _0x2C5522121E4C41F8(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x2C5522121E4C41F8")]
#[doc(alias = "N_0x2C5522121E4C41F8")]
#[inline]
pub fn _0x2c5522121e4c41f8(p0: Entity, p1: i32, p2: bool) {
    invoke(0x2C5522121E4C41F8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x2D409706ACA59955` — Native ID `0x2D409706ACA59955` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2D409706ACA59955`
/// - C++ signature: `void _0x2D409706ACA59955(int p0, int p1)`
#[doc(alias = "_0x2D409706ACA59955")]
#[doc(alias = "N_0x2D409706ACA59955")]
#[inline]
pub fn _0x2d409706aca59955(p0: i32, p1: i32) {
    invoke(0x2D409706ACA59955, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x2DBA2FFFBC28D8D8` — Native ID `0x2DBA2FFFBC28D8D8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2DBA2FFFBC28D8D8`
/// - C++ signature: `void _0x2DBA2FFFBC28D8D8(Entity p0)`
#[doc(alias = "_0x2DBA2FFFBC28D8D8")]
#[doc(alias = "N_0x2DBA2FFFBC28D8D8")]
#[inline]
pub fn _0x2dba2fffbc28d8d8(p0: Entity) {
    invoke(0x2DBA2FFFBC28D8D8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x2DCDECD1DE3C225A` — Native ID `0x2DCDECD1DE3C225A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2DCDECD1DE3C225A`
/// - C++ signature: `Hash _0x2DCDECD1DE3C225A(int p0)`
#[doc(alias = "_0x2DCDECD1DE3C225A")]
#[doc(alias = "N_0x2DCDECD1DE3C225A")]
#[inline]
pub fn _0x2dcdecd1de3c225a(p0: i32) -> Hash {
    invoke(0x2DCDECD1DE3C225A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x2EE5142344976F73` — Native ID `0x2EE5142344976F73` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2EE5142344976F73`
/// - C++ signature: `void _0x2EE5142344976F73(Entity p0)`
#[doc(alias = "_0x2EE5142344976F73")]
#[doc(alias = "N_0x2EE5142344976F73")]
#[inline]
pub fn _0x2ee5142344976f73(p0: Entity) {
    invoke(0x2EE5142344976F73, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x2FA6155207FE6D2E` — Native ID `0x2FA6155207FE6D2E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2FA6155207FE6D2E`
/// - C++ signature: `void _0x2FA6155207FE6D2E(float p0)`
#[doc(alias = "_0x2FA6155207FE6D2E")]
#[doc(alias = "N_0x2FA6155207FE6D2E")]
#[inline]
pub fn _0x2fa6155207fe6d2e(p0: f32) {
    invoke(0x2FA6155207FE6D2E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x2FCC5740A93ADE31` — Native ID `0x2FCC5740A93ADE31` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2FCC5740A93ADE31`
/// - C++ signature: `void _0x2FCC5740A93ADE31(Entity p0, Hash p1)`
#[doc(alias = "_0x2FCC5740A93ADE31")]
#[doc(alias = "N_0x2FCC5740A93ADE31")]
#[inline]
pub fn _0x2fcc5740a93ade31(p0: Entity, p1: Hash) {
    invoke(0x2FCC5740A93ADE31, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x3063EDA694C26A7B` — Native ID `0x3063EDA694C26A7B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3063EDA694C26A7B`
/// - C++ signature: `void _0x3063EDA694C26A7B()`
#[doc(alias = "_0x3063EDA694C26A7B")]
#[doc(alias = "N_0x3063EDA694C26A7B")]
#[inline]
pub fn _0x3063eda694c26a7b() {
    invoke(0x3063EDA694C26A7B, |_| {})
}

/// `PED::_0x306AFA331466B2DB` — Native ID `0x306AFA331466B2DB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x306AFA331466B2DB`
/// - C++ signature: `BOOL _0x306AFA331466B2DB()`
#[doc(alias = "_0x306AFA331466B2DB")]
#[doc(alias = "N_0x306AFA331466B2DB")]
#[inline]
pub fn _0x306afa331466b2db() -> bool {
    invoke(0x306AFA331466B2DB, |_| {})
}

/// `PED::_0x30C33E1C061B4932` — Native ID `0x30C33E1C061B4932` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x30C33E1C061B4932`
/// - C++ signature: `void _0x30C33E1C061B4932(Entity p0, Hash p1, int p2)`
#[doc(alias = "_0x30C33E1C061B4932")]
#[doc(alias = "N_0x30C33E1C061B4932")]
#[inline]
pub fn _0x30c33e1c061b4932(p0: Entity, p1: Hash, p2: i32) {
    invoke(0x30C33E1C061B4932, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x30C5016110C16335` — Native ID `0x30C5016110C16335` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x30C5016110C16335`
/// - C++ signature: `void _0x30C5016110C16335(int p0, int p1, int p2)`
#[doc(alias = "_0x30C5016110C16335")]
#[doc(alias = "N_0x30C5016110C16335")]
#[inline]
pub fn _0x30c5016110c16335(p0: i32, p1: i32, p2: i32) {
    invoke(0x30C5016110C16335, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x30F42CC01F24E325` — Native ID `0x30F42CC01F24E325` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x30F42CC01F24E325`
/// - C++ signature: `void _0x30F42CC01F24E325(Entity p0, Any p1)`
#[doc(alias = "_0x30F42CC01F24E325")]
#[doc(alias = "N_0x30F42CC01F24E325")]
#[inline]
pub fn _0x30f42cc01f24e325(p0: Entity, p1: Any) {
    invoke(0x30F42CC01F24E325, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x313A665390F9BECD` — Native ID `0x313A665390F9BECD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x313A665390F9BECD`
/// - C++ signature: `void _0x313A665390F9BECD(Any p0, Any p1)`
#[doc(alias = "_0x313A665390F9BECD")]
#[doc(alias = "N_0x313A665390F9BECD")]
#[inline]
pub fn _0x313a665390f9becd(p0: Any, p1: Any) {
    invoke(0x313A665390F9BECD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x33850F3023300CD0` — Native ID `0x33850F3023300CD0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x33850F3023300CD0`
/// - C++ signature: `void _0x33850F3023300CD0(int p0, float p1)`
#[doc(alias = "_0x33850F3023300CD0")]
#[doc(alias = "N_0x33850F3023300CD0")]
#[inline]
pub fn _0x33850f3023300cd0(p0: i32, p1: f32) {
    invoke(0x33850F3023300CD0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x344739AAF8F29535` — Native ID `0x344739AAF8F29535` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x344739AAF8F29535`
/// - C++ signature: `void _0x344739AAF8F29535(Entity p0, int p1)`
#[doc(alias = "_0x344739AAF8F29535")]
#[doc(alias = "N_0x344739AAF8F29535")]
#[inline]
pub fn _0x344739aaf8f29535(p0: Entity, p1: i32) {
    invoke(0x344739AAF8F29535, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x35AA1A4E49E43CEA` — Native ID `0x35AA1A4E49E43CEA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x35AA1A4E49E43CEA`
/// - C++ signature: `BOOL _0x35AA1A4E49E43CEA(int p0, int p1)`
#[doc(alias = "_0x35AA1A4E49E43CEA")]
#[doc(alias = "N_0x35AA1A4E49E43CEA")]
#[inline]
pub fn _0x35aa1a4e49e43cea(p0: i32, p1: i32) -> bool {
    invoke(0x35AA1A4E49E43CEA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x379EC409C764E2E7` — Native ID `0x379EC409C764E2E7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x379EC409C764E2E7`
/// - C++ signature: `BOOL _0x379EC409C764E2E7(Entity p0)`
#[doc(alias = "_0x379EC409C764E2E7")]
#[doc(alias = "N_0x379EC409C764E2E7")]
#[inline]
pub fn _0x379ec409c764e2e7(p0: Entity) -> bool {
    invoke(0x379EC409C764E2E7, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x37CC393D1535153C` — Native ID `0x37CC393D1535153C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x37CC393D1535153C`
/// - C++ signature: `BOOL _0x37CC393D1535153C(Vector3 p0)`
#[doc(alias = "_0x37CC393D1535153C")]
#[doc(alias = "N_0x37CC393D1535153C")]
#[inline]
pub fn _0x37cc393d1535153c(p0: Vector3) -> bool {
    invoke(0x37CC393D1535153C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x3807D83E3CB68889` — Native ID `0x3807D83E3CB68889` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3807D83E3CB68889`
/// - C++ signature: `BOOL _0x3807D83E3CB68889(Entity p0, int p1)`
#[doc(alias = "_0x3807D83E3CB68889")]
#[doc(alias = "N_0x3807D83E3CB68889")]
#[inline]
pub fn _0x3807d83e3cb68889(p0: Entity, p1: i32) -> bool {
    invoke(0x3807D83E3CB68889, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x382010F8E2E729CB` — Native ID `0x382010F8E2E729CB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x382010F8E2E729CB`
/// - C++ signature: `void _0x382010F8E2E729CB(Entity p0, int p1, float p2)`
#[doc(alias = "_0x382010F8E2E729CB")]
#[doc(alias = "N_0x382010F8E2E729CB")]
#[inline]
pub fn _0x382010f8e2e729cb(p0: Entity, p1: i32, p2: f32) {
    invoke(0x382010F8E2E729CB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x383FE10E9DA2DA5C` — Native ID `0x383FE10E9DA2DA5C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x383FE10E9DA2DA5C`
/// - C++ signature: `int _0x383FE10E9DA2DA5C(int p0)`
#[doc(alias = "_0x383FE10E9DA2DA5C")]
#[doc(alias = "N_0x383FE10E9DA2DA5C")]
#[inline]
pub fn _0x383fe10e9da2da5c(p0: i32) -> i32 {
    invoke(0x383FE10E9DA2DA5C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x3879AA499D7513C7` — Native ID `0x3879AA499D7513C7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3879AA499D7513C7`
/// - C++ signature: `Any _0x3879AA499D7513C7(int p0)`
#[doc(alias = "_0x3879AA499D7513C7")]
#[doc(alias = "N_0x3879AA499D7513C7")]
#[inline]
pub fn _0x3879aa499d7513c7(p0: i32) -> Any {
    invoke(0x3879AA499D7513C7, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x388DC74CB5038D77` — Native ID `0x388DC74CB5038D77` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x388DC74CB5038D77`
/// - C++ signature: `BOOL _0x388DC74CB5038D77(Entity p0)`
#[doc(alias = "_0x388DC74CB5038D77")]
#[doc(alias = "N_0x388DC74CB5038D77")]
#[inline]
pub fn _0x388dc74cb5038d77(p0: Entity) -> bool {
    invoke(0x388DC74CB5038D77, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x38CE207FD2689242` — Native ID `0x38CE207FD2689242` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x38CE207FD2689242`
/// - C++ signature: `void _0x38CE207FD2689242(Entity p0)`
#[doc(alias = "_0x38CE207FD2689242")]
#[doc(alias = "N_0x38CE207FD2689242")]
#[inline]
pub fn _0x38ce207fd2689242(p0: Entity) {
    invoke(0x38CE207FD2689242, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x399E0B206844DDFF` — Native ID `0x399E0B206844DDFF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x399E0B206844DDFF`
/// - C++ signature: `void _0x399E0B206844DDFF(Any p0, Any p1)`
#[doc(alias = "_0x399E0B206844DDFF")]
#[doc(alias = "N_0x399E0B206844DDFF")]
#[inline]
pub fn _0x399e0b206844ddff(p0: Any, p1: Any) {
    invoke(0x399E0B206844DDFF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x3A50383585BB93AA` — Native ID `0x3A50383585BB93AA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3A50383585BB93AA`
/// - C++ signature: `void _0x3A50383585BB93AA(Entity p0, int p1)`
#[doc(alias = "_0x3A50383585BB93AA")]
#[doc(alias = "N_0x3A50383585BB93AA")]
#[inline]
pub fn _0x3a50383585bb93aa(p0: Entity, p1: i32) {
    invoke(0x3A50383585BB93AA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x3AF3ADE13DC2D490` — Native ID `0x3AF3ADE13DC2D490` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3AF3ADE13DC2D490`
/// - C++ signature: `void _0x3AF3ADE13DC2D490(Entity p0, BOOL p1)`
#[doc(alias = "_0x3AF3ADE13DC2D490")]
#[doc(alias = "N_0x3AF3ADE13DC2D490")]
#[inline]
pub fn _0x3af3ade13dc2d490(p0: Entity, p1: bool) {
    invoke(0x3AF3ADE13DC2D490, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x3C237D14184A9CF6` — Native ID `0x3C237D14184A9CF6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3C237D14184A9CF6`
/// - C++ signature: `void _0x3C237D14184A9CF6(Entity p0, float p1)`
#[doc(alias = "_0x3C237D14184A9CF6")]
#[doc(alias = "N_0x3C237D14184A9CF6")]
#[inline]
pub fn _0x3c237d14184a9cf6(p0: Entity, p1: f32) {
    invoke(0x3C237D14184A9CF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x3C57127C15FAD15A` — Native ID `0x3C57127C15FAD15A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3C57127C15FAD15A`
/// - C++ signature: `void _0x3C57127C15FAD15A(Hash p0)`
#[doc(alias = "_0x3C57127C15FAD15A")]
#[doc(alias = "N_0x3C57127C15FAD15A")]
#[inline]
pub fn _0x3c57127c15fad15a(p0: Hash) {
    invoke(0x3C57127C15FAD15A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x3C60D2EF44883225` — Native ID `0x3C60D2EF44883225` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3C60D2EF44883225`
/// - C++ signature: `int _0x3C60D2EF44883225()`
#[doc(alias = "_0x3C60D2EF44883225")]
#[doc(alias = "N_0x3C60D2EF44883225")]
#[inline]
pub fn _0x3c60d2ef44883225() -> i32 {
    invoke(0x3C60D2EF44883225, |_| {})
}

/// `PED::_0x3CF6F9E680CEF858` — Native ID `0x3CF6F9E680CEF858` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3CF6F9E680CEF858`
/// - C++ signature: `void _0x3CF6F9E680CEF858(int p0)`
#[doc(alias = "_0x3CF6F9E680CEF858")]
#[doc(alias = "N_0x3CF6F9E680CEF858")]
#[inline]
pub fn _0x3cf6f9e680cef858(p0: i32) {
    invoke(0x3CF6F9E680CEF858, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x3E488E76D2A7A0E1` — Native ID `0x3E488E76D2A7A0E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3E488E76D2A7A0E1`
/// - C++ signature: `BOOL _0x3E488E76D2A7A0E1(int p0, Any p1)`
#[doc(alias = "_0x3E488E76D2A7A0E1")]
#[doc(alias = "N_0x3E488E76D2A7A0E1")]
#[inline]
pub fn _0x3e488e76d2a7a0e1(p0: i32, p1: Any) -> bool {
    invoke(0x3E488E76D2A7A0E1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x3E81CFC1C0233E07` — Native ID `0x3E81CFC1C0233E07` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3E81CFC1C0233E07`
/// - C++ signature: `void _0x3E81CFC1C0233E07(Entity p0, int p1, float p2)`
#[doc(alias = "_0x3E81CFC1C0233E07")]
#[doc(alias = "N_0x3E81CFC1C0233E07")]
#[inline]
pub fn _0x3e81cfc1c0233e07(p0: Entity, p1: i32, p2: f32) {
    invoke(0x3E81CFC1C0233E07, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x3EBFABE9D5A7677E` — Native ID `0x3EBFABE9D5A7677E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3EBFABE9D5A7677E`
/// - C++ signature: `float _0x3EBFABE9D5A7677E(Entity p0)`
#[doc(alias = "_0x3EBFABE9D5A7677E")]
#[doc(alias = "N_0x3EBFABE9D5A7677E")]
#[inline]
pub fn _0x3ebfabe9d5a7677e(p0: Entity) -> f32 {
    invoke(0x3EBFABE9D5A7677E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x3F087225A764EE54` — Native ID `0x3F087225A764EE54` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3F087225A764EE54`
/// - C++ signature: `Entity _0x3F087225A764EE54(BOOL p0, BOOL p1)`
#[doc(alias = "_0x3F087225A764EE54")]
#[doc(alias = "N_0x3F087225A764EE54")]
#[inline]
pub fn _0x3f087225a764ee54(p0: bool, p1: bool) -> Entity {
    invoke(0x3F087225A764EE54, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x3F2BDF2ECE34FAD6` — Native ID `0x3F2BDF2ECE34FAD6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3F2BDF2ECE34FAD6`
/// - C++ signature: `void _0x3F2BDF2ECE34FAD6(Entity p0)`
#[doc(alias = "_0x3F2BDF2ECE34FAD6")]
#[doc(alias = "N_0x3F2BDF2ECE34FAD6")]
#[inline]
pub fn _0x3f2bdf2ece34fad6(p0: Entity) {
    invoke(0x3F2BDF2ECE34FAD6, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x42048AA32DF5BD8A` — Native ID `0x42048AA32DF5BD8A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x42048AA32DF5BD8A`
/// - C++ signature: `void _0x42048AA32DF5BD8A(Entity p0, int p1)`
#[doc(alias = "_0x42048AA32DF5BD8A")]
#[doc(alias = "N_0x42048AA32DF5BD8A")]
#[inline]
pub fn _0x42048aa32df5bd8a(p0: Entity, p1: i32) {
    invoke(0x42048AA32DF5BD8A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x421D6E6469061F64` — Native ID `0x421D6E6469061F64` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x421D6E6469061F64`
/// - C++ signature: `BOOL _0x421D6E6469061F64(Entity p0, Entity p1)`
#[doc(alias = "_0x421D6E6469061F64")]
#[doc(alias = "N_0x421D6E6469061F64")]
#[inline]
pub fn _0x421d6e6469061f64(p0: Entity, p1: Entity) -> bool {
    invoke(0x421D6E6469061F64, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x42FA75E5B4CCD887` — Native ID `0x42FA75E5B4CCD887` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x42FA75E5B4CCD887`
/// - C++ signature: `Entity _0x42FA75E5B4CCD887(Any p0)`
#[doc(alias = "_0x42FA75E5B4CCD887")]
#[doc(alias = "N_0x42FA75E5B4CCD887")]
#[inline]
pub fn _0x42fa75e5b4ccd887(p0: Any) -> Entity {
    invoke(0x42FA75E5B4CCD887, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x42FC214F767259A1` — Native ID `0x42FC214F767259A1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x42FC214F767259A1`
/// - C++ signature: `float _0x42FC214F767259A1(Entity p0)`
#[doc(alias = "_0x42FC214F767259A1")]
#[doc(alias = "N_0x42FC214F767259A1")]
#[inline]
pub fn _0x42fc214f767259a1(p0: Entity) -> f32 {
    invoke(0x42FC214F767259A1, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x4370DDF79A0D1F61` — Native ID `0x4370DDF79A0D1F61` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4370DDF79A0D1F61`
/// - C++ signature: `void _0x4370DDF79A0D1F61(Entity p0, Any p1)`
#[doc(alias = "_0x4370DDF79A0D1F61")]
#[doc(alias = "N_0x4370DDF79A0D1F61")]
#[inline]
pub fn _0x4370ddf79a0d1f61(p0: Entity, p1: Any) {
    invoke(0x4370DDF79A0D1F61, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x438EF01B6A17C8D7` — Native ID `0x438EF01B6A17C8D7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x438EF01B6A17C8D7`
/// - C++ signature: `void _0x438EF01B6A17C8D7(Entity p0, float p1, int p2)`
#[doc(alias = "_0x438EF01B6A17C8D7")]
#[doc(alias = "N_0x438EF01B6A17C8D7")]
#[inline]
pub fn _0x438ef01b6a17c8d7(p0: Entity, p1: f32, p2: i32) {
    invoke(0x438EF01B6A17C8D7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x45651669594B90BA` — Native ID `0x45651669594B90BA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x45651669594B90BA`
/// - C++ signature: `int _0x45651669594B90BA(int p0)`
#[doc(alias = "_0x45651669594B90BA")]
#[doc(alias = "N_0x45651669594B90BA")]
#[inline]
pub fn _0x45651669594b90ba(p0: i32) -> i32 {
    invoke(0x45651669594B90BA, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x45B71D2E50847A12` — Native ID `0x45B71D2E50847A12` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x45B71D2E50847A12`
/// - C++ signature: `void _0x45B71D2E50847A12(Entity p0)`
#[doc(alias = "_0x45B71D2E50847A12")]
#[doc(alias = "N_0x45B71D2E50847A12")]
#[inline]
pub fn _0x45b71d2e50847a12(p0: Entity) {
    invoke(0x45B71D2E50847A12, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x46B2A15AF2D22DCF` — Native ID `0x46B2A15AF2D22DCF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x46B2A15AF2D22DCF`
/// - C++ signature: `Vector3 _0x46B2A15AF2D22DCF(Vector3 p0, float p1, int p2)`
#[doc(alias = "_0x46B2A15AF2D22DCF")]
#[doc(alias = "N_0x46B2A15AF2D22DCF")]
#[inline]
pub fn _0x46b2a15af2d22dcf(p0: Vector3, p1: f32, p2: i32) -> Vector3 {
    invoke(0x46B2A15AF2D22DCF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x47E1A0E4C2A8730C` — Native ID `0x47E1A0E4C2A8730C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x47E1A0E4C2A8730C`
/// - C++ signature: `int _0x47E1A0E4C2A8730C(int p0)`
#[doc(alias = "_0x47E1A0E4C2A8730C")]
#[doc(alias = "N_0x47E1A0E4C2A8730C")]
#[inline]
pub fn _0x47e1a0e4c2a8730c(p0: i32) -> i32 {
    invoke(0x47E1A0E4C2A8730C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x48726646BBCF10AC` — Native ID `0x48726646BBCF10AC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48726646BBCF10AC`
/// - C++ signature: `void _0x48726646BBCF10AC(Entity p0)`
#[doc(alias = "_0x48726646BBCF10AC")]
#[doc(alias = "N_0x48726646BBCF10AC")]
#[inline]
pub fn _0x48726646bbcf10ac(p0: Entity) {
    invoke(0x48726646BBCF10AC, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x48DD2B067C5F1F11` — Native ID `0x48DD2B067C5F1F11` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48DD2B067C5F1F11`
/// - C++ signature: `float _0x48DD2B067C5F1F11(Entity p0)`
#[doc(alias = "_0x48DD2B067C5F1F11")]
#[doc(alias = "N_0x48DD2B067C5F1F11")]
#[inline]
pub fn _0x48dd2b067c5f1f11(p0: Entity) -> f32 {
    invoke(0x48DD2B067C5F1F11, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x4983A0AA5394A213` — Native ID `0x4983A0AA5394A213` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4983A0AA5394A213`
/// - C++ signature: `BOOL _0x4983A0AA5394A213(Entity p0)`
#[doc(alias = "_0x4983A0AA5394A213")]
#[doc(alias = "N_0x4983A0AA5394A213")]
#[inline]
pub fn _0x4983a0aa5394a213(p0: Entity) -> bool {
    invoke(0x4983A0AA5394A213, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x49BF8B0B044F142F` — Native ID `0x49BF8B0B044F142F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x49BF8B0B044F142F`
/// - C++ signature: `void _0x49BF8B0B044F142F(Entity p0, float p1)`
#[doc(alias = "_0x49BF8B0B044F142F")]
#[doc(alias = "N_0x49BF8B0B044F142F")]
#[inline]
pub fn _0x49bf8b0b044f142f(p0: Entity, p1: f32) {
    invoke(0x49BF8B0B044F142F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x4A3021953243129D` — Native ID `0x4A3021953243129D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4A3021953243129D`
/// - C++ signature: `BOOL _0x4A3021953243129D(Entity p0)`
#[doc(alias = "_0x4A3021953243129D")]
#[doc(alias = "N_0x4A3021953243129D")]
#[inline]
pub fn _0x4a3021953243129d(p0: Entity) -> bool {
    invoke(0x4A3021953243129D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x4B39FA852F2923A8` — Native ID `0x4B39FA852F2923A8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4B39FA852F2923A8`
/// - C++ signature: `void _0x4B39FA852F2923A8(int p0)`
#[doc(alias = "_0x4B39FA852F2923A8")]
#[doc(alias = "N_0x4B39FA852F2923A8")]
#[inline]
pub fn _0x4b39fa852f2923a8(p0: i32) {
    invoke(0x4B39FA852F2923A8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x4B7555797DC86C67` — Native ID `0x4B7555797DC86C67` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4B7555797DC86C67`
/// - C++ signature: `void _0x4B7555797DC86C67(float p0)`
#[doc(alias = "_0x4B7555797DC86C67")]
#[doc(alias = "N_0x4B7555797DC86C67")]
#[inline]
pub fn _0x4b7555797dc86c67(p0: f32) {
    invoke(0x4B7555797DC86C67, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x4BAA8037E4C3064B` — Native ID `0x4BAA8037E4C3064B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4BAA8037E4C3064B`
/// - C++ signature: `void _0x4BAA8037E4C3064B(Entity p0, float p1, BOOL p2)`
#[doc(alias = "_0x4BAA8037E4C3064B")]
#[doc(alias = "N_0x4BAA8037E4C3064B")]
#[inline]
pub fn _0x4baa8037e4c3064b(p0: Entity, p1: f32, p2: bool) {
    invoke(0x4BAA8037E4C3064B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x4C68AA237855126A` — Native ID `0x4C68AA237855126A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4C68AA237855126A`
/// - C++ signature: `float _0x4C68AA237855126A(Entity p0)`
#[doc(alias = "_0x4C68AA237855126A")]
#[doc(alias = "N_0x4C68AA237855126A")]
#[inline]
pub fn _0x4c68aa237855126a(p0: Entity) -> f32 {
    invoke(0x4C68AA237855126A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x4D29D2CF663C93A0` — Native ID `0x4D29D2CF663C93A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4D29D2CF663C93A0`
/// - C++ signature: `void _0x4D29D2CF663C93A0(Entity p0, Hash p1, float p2)`
#[doc(alias = "_0x4D29D2CF663C93A0")]
#[doc(alias = "N_0x4D29D2CF663C93A0")]
#[inline]
pub fn _0x4d29d2cf663c93a0(p0: Entity, p1: Hash, p2: f32) {
    invoke(0x4D29D2CF663C93A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x4DDFB6DC7BD01457` — Native ID `0x4DDFB6DC7BD01457` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4DDFB6DC7BD01457`
/// - C++ signature: `Hash _0x4DDFB6DC7BD01457(Entity p0, int p1)`
#[doc(alias = "_0x4DDFB6DC7BD01457")]
#[doc(alias = "N_0x4DDFB6DC7BD01457")]
#[inline]
pub fn _0x4ddfb6dc7bd01457(p0: Entity, p1: i32) -> Hash {
    invoke(0x4DDFB6DC7BD01457, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x4E2FDF60E29312C1` — Native ID `0x4E2FDF60E29312C1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4E2FDF60E29312C1`
/// - C++ signature: `void _0x4E2FDF60E29312C1(Entity p0)`
#[doc(alias = "_0x4E2FDF60E29312C1")]
#[doc(alias = "N_0x4E2FDF60E29312C1")]
#[inline]
pub fn _0x4e2fdf60e29312c1(p0: Entity) {
    invoke(0x4E2FDF60E29312C1, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x4E6F915D5756A313` — Native ID `0x4E6F915D5756A313` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4E6F915D5756A313`
/// - C++ signature: `void _0x4E6F915D5756A313(Entity p0, BOOL p1)`
#[doc(alias = "_0x4E6F915D5756A313")]
#[doc(alias = "N_0x4E6F915D5756A313")]
#[inline]
pub fn _0x4e6f915d5756a313(p0: Entity, p1: bool) {
    invoke(0x4E6F915D5756A313, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x4ED9C8D299271553` — Native ID `0x4ED9C8D299271553` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4ED9C8D299271553`
/// - C++ signature: `void _0x4ED9C8D299271553(int p0, Hash p1)`
#[doc(alias = "_0x4ED9C8D299271553")]
#[doc(alias = "N_0x4ED9C8D299271553")]
#[inline]
pub fn _0x4ed9c8d299271553(p0: i32, p1: Hash) {
    invoke(0x4ED9C8D299271553, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x5002B783FE5F3AED` — Native ID `0x5002B783FE5F3AED` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5002B783FE5F3AED`
/// - C++ signature: `void _0x5002B783FE5F3AED(Entity p0, Hash p1)`
#[doc(alias = "_0x5002B783FE5F3AED")]
#[doc(alias = "N_0x5002B783FE5F3AED")]
#[inline]
pub fn _0x5002b783fe5f3aed(p0: Entity, p1: Hash) {
    invoke(0x5002B783FE5F3AED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x5024FE6DF99FBFD5` — Native ID `0x5024FE6DF99FBFD5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5024FE6DF99FBFD5`
/// - C++ signature: `void _0x5024FE6DF99FBFD5(Entity p0, float p1)`
#[doc(alias = "_0x5024FE6DF99FBFD5")]
#[doc(alias = "N_0x5024FE6DF99FBFD5")]
#[inline]
pub fn _0x5024fe6df99fbfd5(p0: Entity, p1: f32) {
    invoke(0x5024FE6DF99FBFD5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x5079DD0EC2ECD28B` — Native ID `0x5079DD0EC2ECD28B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5079DD0EC2ECD28B`
/// - C++ signature: `BOOL _0x5079DD0EC2ECD28B()`
#[doc(alias = "_0x5079DD0EC2ECD28B")]
#[doc(alias = "N_0x5079DD0EC2ECD28B")]
#[inline]
pub fn _0x5079dd0ec2ecd28b() -> bool {
    invoke(0x5079DD0EC2ECD28B, |_| {})
}

/// `PED::_0x5117488EEC420EA9` — Native ID `0x5117488EEC420EA9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5117488EEC420EA9`
/// - C++ signature: `void _0x5117488EEC420EA9(Entity p0, int p1)`
#[doc(alias = "_0x5117488EEC420EA9")]
#[doc(alias = "N_0x5117488EEC420EA9")]
#[inline]
pub fn _0x5117488eec420ea9(p0: Entity, p1: i32) {
    invoke(0x5117488EEC420EA9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x516322E6F37A93FD` — Native ID `0x516322E6F37A93FD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x516322E6F37A93FD`
/// - C++ signature: `void _0x516322E6F37A93FD(Entity p0, Hash p1)`
#[doc(alias = "_0x516322E6F37A93FD")]
#[doc(alias = "N_0x516322E6F37A93FD")]
#[inline]
pub fn _0x516322e6f37a93fd(p0: Entity, p1: Hash) {
    invoke(0x516322E6F37A93FD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x516A49E480F6F6A7` — Native ID `0x516A49E480F6F6A7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x516A49E480F6F6A7`
/// - C++ signature: `BOOL _0x516A49E480F6F6A7(Entity p0, int p1)`
#[doc(alias = "_0x516A49E480F6F6A7")]
#[doc(alias = "N_0x516A49E480F6F6A7")]
#[inline]
pub fn _0x516a49e480f6f6a7(p0: Entity, p1: i32) -> bool {
    invoke(0x516A49E480F6F6A7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x519147A7E5AB0182` — Native ID `0x519147A7E5AB0182` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x519147A7E5AB0182`
/// - C++ signature: `void _0x519147A7E5AB0182(Entity p0, BOOL p1)`
#[doc(alias = "_0x519147A7E5AB0182")]
#[doc(alias = "N_0x519147A7E5AB0182")]
#[inline]
pub fn _0x519147a7e5ab0182(p0: Entity, p1: bool) {
    invoke(0x519147A7E5AB0182, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x5342057DE5A227FD` — Native ID `0x5342057DE5A227FD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5342057DE5A227FD`
/// - C++ signature: `BOOL _0x5342057DE5A227FD(Entity p0, Hash p1)`
#[doc(alias = "_0x5342057DE5A227FD")]
#[doc(alias = "N_0x5342057DE5A227FD")]
#[inline]
pub fn _0x5342057de5a227fd(p0: Entity, p1: Hash) -> bool {
    invoke(0x5342057DE5A227FD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x545B9DF63BF0C37A` — Native ID `0x545B9DF63BF0C37A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x545B9DF63BF0C37A`
/// - C++ signature: `void _0x545B9DF63BF0C37A(Entity p0, BOOL p1)`
#[doc(alias = "_0x545B9DF63BF0C37A")]
#[doc(alias = "N_0x545B9DF63BF0C37A")]
#[inline]
pub fn _0x545b9df63bf0c37a(p0: Entity, p1: bool) {
    invoke(0x545B9DF63BF0C37A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x54B629567F80CD9A` — Native ID `0x54B629567F80CD9A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x54B629567F80CD9A`
/// - C++ signature: `BOOL _0x54B629567F80CD9A(Entity p0, Any p1)`
#[doc(alias = "_0x54B629567F80CD9A")]
#[doc(alias = "N_0x54B629567F80CD9A")]
#[inline]
pub fn _0x54b629567f80cd9a(p0: Entity, p1: Any) -> bool {
    invoke(0x54B629567F80CD9A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x54D7E080B8E64ED9` — Native ID `0x54D7E080B8E64ED9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x54D7E080B8E64ED9`
/// - C++ signature: `void _0x54D7E080B8E64ED9(Entity p0)`
#[doc(alias = "_0x54D7E080B8E64ED9")]
#[doc(alias = "N_0x54D7E080B8E64ED9")]
#[inline]
pub fn _0x54d7e080b8e64ed9(p0: Entity) {
    invoke(0x54D7E080B8E64ED9, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x55B556B1A49A69CE` — Native ID `0x55B556B1A49A69CE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x55B556B1A49A69CE`
/// - C++ signature: `void _0x55B556B1A49A69CE(Entity p0, int p1)`
#[doc(alias = "_0x55B556B1A49A69CE")]
#[doc(alias = "N_0x55B556B1A49A69CE")]
#[inline]
pub fn _0x55b556b1a49a69ce(p0: Entity, p1: i32) {
    invoke(0x55B556B1A49A69CE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x55F58B62FE399A9B` — Native ID `0x55F58B62FE399A9B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x55F58B62FE399A9B`
/// - C++ signature: `BOOL _0x55F58B62FE399A9B(Entity p0, int p1)`
#[doc(alias = "_0x55F58B62FE399A9B")]
#[doc(alias = "N_0x55F58B62FE399A9B")]
#[inline]
pub fn _0x55f58b62fe399a9b(p0: Entity, p1: i32) -> bool {
    invoke(0x55F58B62FE399A9B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x56F4844DF08DFD65` — Native ID `0x56F4844DF08DFD65` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x56F4844DF08DFD65`
/// - C++ signature: `BOOL _0x56F4844DF08DFD65(Entity p0, int p1, int p2, int p3, int p4)`
#[doc(alias = "_0x56F4844DF08DFD65")]
#[doc(alias = "N_0x56F4844DF08DFD65")]
#[inline]
pub fn _0x56f4844df08dfd65(p0: Entity, p1: i32, p2: i32, p3: i32, p4: i32) -> bool {
    invoke(0x56F4844DF08DFD65, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::_0x575318448FBD32EA` — Native ID `0x575318448FBD32EA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x575318448FBD32EA`
/// - C++ signature: `void _0x575318448FBD32EA(Entity p0, int p1, int p2)`
#[doc(alias = "_0x575318448FBD32EA")]
#[doc(alias = "N_0x575318448FBD32EA")]
#[inline]
pub fn _0x575318448fbd32ea(p0: Entity, p1: i32, p2: i32) {
    invoke(0x575318448FBD32EA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x57EBCFE1329660B8` — Native ID `0x57EBCFE1329660B8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x57EBCFE1329660B8`
/// - C++ signature: `BOOL _0x57EBCFE1329660B8(Entity p0)`
#[doc(alias = "_0x57EBCFE1329660B8")]
#[doc(alias = "N_0x57EBCFE1329660B8")]
#[inline]
pub fn _0x57ebcfe1329660b8(p0: Entity) -> bool {
    invoke(0x57EBCFE1329660B8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x582CE5FAC780410F` — Native ID `0x582CE5FAC780410F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x582CE5FAC780410F`
/// - C++ signature: `void _0x582CE5FAC780410F(Entity p0, Vector3 p1, float p2, int p3, BOOL p4)`
#[doc(alias = "_0x582CE5FAC780410F")]
#[doc(alias = "N_0x582CE5FAC780410F")]
#[inline]
pub fn _0x582ce5fac780410f(p0: Entity, p1: Vector3, p2: f32, p3: i32, p4: bool) {
    invoke(0x582CE5FAC780410F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::_0x59791CA11BEAE9E6` — Native ID `0x59791CA11BEAE9E6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x59791CA11BEAE9E6`
/// - C++ signature: `void _0x59791CA11BEAE9E6(Entity p0, int p1, int p2)`
#[doc(alias = "_0x59791CA11BEAE9E6")]
#[doc(alias = "N_0x59791CA11BEAE9E6")]
#[inline]
pub fn _0x59791ca11beae9e6(p0: Entity, p1: i32, p2: i32) {
    invoke(0x59791CA11BEAE9E6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x5B0D5C1759968CEC` — Native ID `0x5B0D5C1759968CEC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5B0D5C1759968CEC`
/// - C++ signature: `void _0x5B0D5C1759968CEC(Entity p0, BOOL p1)`
#[doc(alias = "_0x5B0D5C1759968CEC")]
#[doc(alias = "N_0x5B0D5C1759968CEC")]
#[inline]
pub fn _0x5b0d5c1759968cec(p0: Entity, p1: bool) {
    invoke(0x5B0D5C1759968CEC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x5CC0CC02DE7DCDBB` — Native ID `0x5CC0CC02DE7DCDBB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5CC0CC02DE7DCDBB`
/// - C++ signature: `void _0x5CC0CC02DE7DCDBB()`
#[doc(alias = "_0x5CC0CC02DE7DCDBB")]
#[doc(alias = "N_0x5CC0CC02DE7DCDBB")]
#[inline]
pub fn _0x5cc0cc02de7dcdbb() {
    invoke(0x5CC0CC02DE7DCDBB, |_| {})
}

/// `PED::_0x5EBF4ADCC6B66A5A` — Native ID `0x5EBF4ADCC6B66A5A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5EBF4ADCC6B66A5A`
/// - C++ signature: `void _0x5EBF4ADCC6B66A5A(Entity p0, Entity p1)`
#[doc(alias = "_0x5EBF4ADCC6B66A5A")]
#[doc(alias = "N_0x5EBF4ADCC6B66A5A")]
#[inline]
pub fn _0x5ebf4adcc6b66a5a(p0: Entity, p1: Entity) {
    invoke(0x5EBF4ADCC6B66A5A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x5F561C8939A0B416` — Native ID `0x5F561C8939A0B416` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5F561C8939A0B416`
/// - C++ signature: `float _0x5F561C8939A0B416(Entity p0, int p1)`
#[doc(alias = "_0x5F561C8939A0B416")]
#[doc(alias = "N_0x5F561C8939A0B416")]
#[inline]
pub fn _0x5f561c8939a0b416(p0: Entity, p1: i32) -> f32 {
    invoke(0x5F561C8939A0B416, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x61911F28A157AEF7` — Native ID `0x61911F28A157AEF7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x61911F28A157AEF7`
/// - C++ signature: `void _0x61911F28A157AEF7(BOOL p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x61911F28A157AEF7")]
#[doc(alias = "N_0x61911F28A157AEF7")]
#[inline]
pub fn _0x61911f28a157aef7(p0: bool, p1: bool, p2: bool) {
    invoke(0x61911F28A157AEF7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x6210BAEAC5E57E0E` — Native ID `0x6210BAEAC5E57E0E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6210BAEAC5E57E0E`
/// - C++ signature: `void _0x6210BAEAC5E57E0E(Entity p0)`
#[doc(alias = "_0x6210BAEAC5E57E0E")]
#[doc(alias = "N_0x6210BAEAC5E57E0E")]
#[inline]
pub fn _0x6210baeac5e57e0e(p0: Entity) {
    invoke(0x6210BAEAC5E57E0E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x637CD35DA1190333` — Native ID `0x637CD35DA1190333` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x637CD35DA1190333`
/// - C++ signature: `Vector3 _0x637CD35DA1190333(Entity p0)`
#[doc(alias = "_0x637CD35DA1190333")]
#[doc(alias = "N_0x637CD35DA1190333")]
#[inline]
pub fn _0x637cd35da1190333(p0: Entity) -> Vector3 {
    invoke(0x637CD35DA1190333, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x6428F39CE8F198F5` — Native ID `0x6428F39CE8F198F5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6428F39CE8F198F5`
/// - C++ signature: `BOOL _0x6428F39CE8F198F5(Entity p0, int p1)`
#[doc(alias = "_0x6428F39CE8F198F5")]
#[doc(alias = "N_0x6428F39CE8F198F5")]
#[inline]
pub fn _0x6428f39ce8f198f5(p0: Entity, p1: i32) -> bool {
    invoke(0x6428F39CE8F198F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x645D354421E46E97` — Native ID `0x645D354421E46E97` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x645D354421E46E97`
/// - C++ signature: `void _0x645D354421E46E97(Entity p0)`
#[doc(alias = "_0x645D354421E46E97")]
#[doc(alias = "N_0x645D354421E46E97")]
#[inline]
pub fn _0x645d354421e46e97(p0: Entity) {
    invoke(0x645D354421E46E97, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x65906998C42CE8FF` — Native ID `0x65906998C42CE8FF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x65906998C42CE8FF`
/// - C++ signature: `void _0x65906998C42CE8FF(Entity p0, Hash p1)`
#[doc(alias = "_0x65906998C42CE8FF")]
#[doc(alias = "N_0x65906998C42CE8FF")]
#[inline]
pub fn _0x65906998c42ce8ff(p0: Entity, p1: Hash) {
    invoke(0x65906998C42CE8FF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x6652173C0D388D13` — Native ID `0x6652173C0D388D13` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6652173C0D388D13`
/// - C++ signature: `void _0x6652173C0D388D13(Entity p0)`
#[doc(alias = "_0x6652173C0D388D13")]
#[doc(alias = "N_0x6652173C0D388D13")]
#[inline]
pub fn _0x6652173c0d388d13(p0: Entity) {
    invoke(0x6652173C0D388D13, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x66E4AFB22913D6D9` — Native ID `0x66E4AFB22913D6D9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x66E4AFB22913D6D9`
/// - C++ signature: `void _0x66E4AFB22913D6D9(Entity p0, int p1)`
#[doc(alias = "_0x66E4AFB22913D6D9")]
#[doc(alias = "N_0x66E4AFB22913D6D9")]
#[inline]
pub fn _0x66e4afb22913d6d9(p0: Entity, p1: i32) {
    invoke(0x66E4AFB22913D6D9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x67530AF895703165` — Native ID `0x67530AF895703165` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67530AF895703165`
/// - C++ signature: `void _0x67530AF895703165(Entity p0, BOOL p1)`
#[doc(alias = "_0x67530AF895703165")]
#[doc(alias = "N_0x67530AF895703165")]
#[inline]
pub fn _0x67530af895703165(p0: Entity, p1: bool) {
    invoke(0x67530AF895703165, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x67CE305FCA5A9DD2` — Native ID `0x67CE305FCA5A9DD2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67CE305FCA5A9DD2`
/// - C++ signature: `void _0x67CE305FCA5A9DD2(Entity p0)`
#[doc(alias = "_0x67CE305FCA5A9DD2")]
#[doc(alias = "N_0x67CE305FCA5A9DD2")]
#[inline]
pub fn _0x67ce305fca5a9dd2(p0: Entity) {
    invoke(0x67CE305FCA5A9DD2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x67DFC8F39FF4422D` — Native ID `0x67DFC8F39FF4422D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67DFC8F39FF4422D`
/// - C++ signature: `void _0x67DFC8F39FF4422D(Entity p0)`
#[doc(alias = "_0x67DFC8F39FF4422D")]
#[doc(alias = "N_0x67DFC8F39FF4422D")]
#[inline]
pub fn _0x67dfc8f39ff4422d(p0: Entity) {
    invoke(0x67DFC8F39FF4422D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x6816C417B7191100` — Native ID `0x6816C417B7191100` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6816C417B7191100`
/// - C++ signature: `int _0x6816C417B7191100(Entity p0, int p1)`
#[doc(alias = "_0x6816C417B7191100")]
#[doc(alias = "N_0x6816C417B7191100")]
#[inline]
pub fn _0x6816c417b7191100(p0: Entity, p1: i32) -> i32 {
    invoke(0x6816C417B7191100, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x6878AF0098D7DBAE` — Native ID `0x6878AF0098D7DBAE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6878AF0098D7DBAE`
/// - C++ signature: `void _0x6878AF0098D7DBAE(int p0, int p1)`
#[doc(alias = "_0x6878AF0098D7DBAE")]
#[doc(alias = "N_0x6878AF0098D7DBAE")]
#[inline]
pub fn _0x6878af0098d7dbae(p0: i32, p1: i32) {
    invoke(0x6878AF0098D7DBAE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x68915BF02FAFDE5E` — Native ID `0x68915BF02FAFDE5E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x68915BF02FAFDE5E`
/// - C++ signature: `void _0x68915BF02FAFDE5E(Entity p0, Hash p1, int p2)`
#[doc(alias = "_0x68915BF02FAFDE5E")]
#[doc(alias = "N_0x68915BF02FAFDE5E")]
#[inline]
pub fn _0x68915bf02fafde5e(p0: Entity, p1: Hash, p2: i32) {
    invoke(0x68915BF02FAFDE5E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x68EF9B06B8871B09` — Native ID `0x68EF9B06B8871B09` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x68EF9B06B8871B09`
/// - C++ signature: `void _0x68EF9B06B8871B09(float p0)`
#[doc(alias = "_0x68EF9B06B8871B09")]
#[doc(alias = "N_0x68EF9B06B8871B09")]
#[inline]
pub fn _0x68ef9b06b8871b09(p0: f32) {
    invoke(0x68EF9B06B8871B09, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x69E888B9B88DD7CB` — Native ID `0x69E888B9B88DD7CB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x69E888B9B88DD7CB`
/// - C++ signature: `float _0x69E888B9B88DD7CB(Entity p0, int p1)`
#[doc(alias = "_0x69E888B9B88DD7CB")]
#[doc(alias = "N_0x69E888B9B88DD7CB")]
#[inline]
pub fn _0x69e888b9b88dd7cb(p0: Entity, p1: i32) -> f32 {
    invoke(0x69E888B9B88DD7CB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x6A3DF5ED54C0F230` — Native ID `0x6A3DF5ED54C0F230` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A3DF5ED54C0F230`
/// - C++ signature: `BOOL _0x6A3DF5ED54C0F230(Entity p0, Entity p1)`
#[doc(alias = "_0x6A3DF5ED54C0F230")]
#[doc(alias = "N_0x6A3DF5ED54C0F230")]
#[inline]
pub fn _0x6a3df5ed54c0f230(p0: Entity, p1: Entity) -> bool {
    invoke(0x6A3DF5ED54C0F230, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x6A46AA81E4012DFB` — Native ID `0x6A46AA81E4012DFB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A46AA81E4012DFB`
/// - C++ signature: `void _0x6A46AA81E4012DFB(Entity p0, BOOL p1)`
#[doc(alias = "_0x6A46AA81E4012DFB")]
#[doc(alias = "N_0x6A46AA81E4012DFB")]
#[inline]
pub fn _0x6a46aa81e4012dfb(p0: Entity, p1: bool) {
    invoke(0x6A46AA81E4012DFB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x6ABA2E98BEFAF6EC` — Native ID `0x6ABA2E98BEFAF6EC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6ABA2E98BEFAF6EC`
/// - C++ signature: `void _0x6ABA2E98BEFAF6EC()`
#[doc(alias = "_0x6ABA2E98BEFAF6EC")]
#[doc(alias = "N_0x6ABA2E98BEFAF6EC")]
#[inline]
pub fn _0x6aba2e98befaf6ec() {
    invoke(0x6ABA2E98BEFAF6EC, |_| {})
}

/// `PED::_0x6B61356A2F44E035` — Native ID `0x6B61356A2F44E035` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6B61356A2F44E035`
/// - C++ signature: `void _0x6B61356A2F44E035(Entity p0, Hash p1)`
#[doc(alias = "_0x6B61356A2F44E035")]
#[doc(alias = "N_0x6B61356A2F44E035")]
#[inline]
pub fn _0x6b61356a2f44e035(p0: Entity, p1: Hash) {
    invoke(0x6B61356A2F44E035, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x6D678B0C53CF4581` — Native ID `0x6D678B0C53CF4581` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6D678B0C53CF4581`
/// - C++ signature: `void _0x6D678B0C53CF4581(Entity p0, float p1)`
#[doc(alias = "_0x6D678B0C53CF4581")]
#[doc(alias = "N_0x6D678B0C53CF4581")]
#[inline]
pub fn _0x6d678b0c53cf4581(p0: Entity, p1: f32) {
    invoke(0x6D678B0C53CF4581, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x6FFAB5DFE61D6A06` — Native ID `0x6FFAB5DFE61D6A06` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6FFAB5DFE61D6A06`
/// - C++ signature: `void _0x6FFAB5DFE61D6A06(Entity p0, BOOL p1)`
#[doc(alias = "_0x6FFAB5DFE61D6A06")]
#[doc(alias = "N_0x6FFAB5DFE61D6A06")]
#[inline]
pub fn _0x6ffab5dfe61d6a06(p0: Entity, p1: bool) {
    invoke(0x6FFAB5DFE61D6A06, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x70B54640DE6D2450` — Native ID `0x70B54640DE6D2450` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x70B54640DE6D2450`
/// - C++ signature: `void _0x70B54640DE6D2450(Entity p0)`
#[doc(alias = "_0x70B54640DE6D2450")]
#[doc(alias = "N_0x70B54640DE6D2450")]
#[inline]
pub fn _0x70b54640de6d2450(p0: Entity) {
    invoke(0x70B54640DE6D2450, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x70D4F90A3421A63B` — Native ID `0x70D4F90A3421A63B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x70D4F90A3421A63B`
/// - C++ signature: `void _0x70D4F90A3421A63B(Entity p0, Hash p1, float p2)`
#[doc(alias = "_0x70D4F90A3421A63B")]
#[doc(alias = "N_0x70D4F90A3421A63B")]
#[inline]
pub fn _0x70d4f90a3421a63b(p0: Entity, p1: Hash, p2: f32) {
    invoke(0x70D4F90A3421A63B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x710D79102609B4E2` — Native ID `0x710D79102609B4E2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x710D79102609B4E2`
/// - C++ signature: `void _0x710D79102609B4E2(float p0)`
#[doc(alias = "_0x710D79102609B4E2")]
#[doc(alias = "N_0x710D79102609B4E2")]
#[inline]
pub fn _0x710d79102609b4e2(p0: f32) {
    invoke(0x710D79102609B4E2, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x71BFC8A6314BF498` — Native ID `0x71BFC8A6314BF498` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x71BFC8A6314BF498`
/// - C++ signature: `int _0x71BFC8A6314BF498(int p0)`
#[doc(alias = "_0x71BFC8A6314BF498")]
#[doc(alias = "N_0x71BFC8A6314BF498")]
#[inline]
pub fn _0x71bfc8a6314bf498(p0: i32) -> i32 {
    invoke(0x71BFC8A6314BF498, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x722A762503ED00B8` — Native ID `0x722A762503ED00B8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x722A762503ED00B8`
/// - C++ signature: `Hash _0x722A762503ED00B8(Entity p0, BOOL p1)`
#[doc(alias = "_0x722A762503ED00B8")]
#[doc(alias = "N_0x722A762503ED00B8")]
#[inline]
pub fn _0x722a762503ed00b8(p0: Entity, p1: bool) -> Hash {
    invoke(0x722A762503ED00B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x72B00F2F7F2ACB0B` — Native ID `0x72B00F2F7F2ACB0B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x72B00F2F7F2ACB0B`
/// - C++ signature: `void _0x72B00F2F7F2ACB0B(int p0)`
#[doc(alias = "_0x72B00F2F7F2ACB0B")]
#[doc(alias = "N_0x72B00F2F7F2ACB0B")]
#[inline]
pub fn _0x72b00f2f7f2acb0b(p0: i32) {
    invoke(0x72B00F2F7F2ACB0B, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x73E621B80D6D9247` — Native ID `0x73E621B80D6D9247` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x73E621B80D6D9247`
/// - C++ signature: `Entity _0x73E621B80D6D9247(Entity p0)`
#[doc(alias = "_0x73E621B80D6D9247")]
#[doc(alias = "N_0x73E621B80D6D9247")]
#[inline]
pub fn _0x73e621b80d6d9247(p0: Entity) -> Entity {
    invoke(0x73E621B80D6D9247, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x7407071E26401238` — Native ID `0x7407071E26401238` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7407071E26401238`
/// - C++ signature: `void _0x7407071E26401238(Entity p0, BOOL p1)`
#[doc(alias = "_0x7407071E26401238")]
#[doc(alias = "N_0x7407071E26401238")]
#[inline]
pub fn _0x7407071e26401238(p0: Entity, p1: bool) {
    invoke(0x7407071E26401238, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x74F8B4CEE63F4C87` — Native ID `0x74F8B4CEE63F4C87` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x74F8B4CEE63F4C87`
/// - C++ signature: `void _0x74F8B4CEE63F4C87(Hash p0, BOOL p1)`
#[doc(alias = "_0x74F8B4CEE63F4C87")]
#[doc(alias = "N_0x74F8B4CEE63F4C87")]
#[inline]
pub fn _0x74f8b4cee63f4c87(p0: Hash, p1: bool) {
    invoke(0x74F8B4CEE63F4C87, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x75691FE93672D757` — Native ID `0x75691FE93672D757` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x75691FE93672D757`
/// - C++ signature: `void _0x75691FE93672D757(Entity p0, Any p1)`
#[doc(alias = "_0x75691FE93672D757")]
#[doc(alias = "N_0x75691FE93672D757")]
#[inline]
pub fn _0x75691fe93672d757(p0: Entity, p1: Any) {
    invoke(0x75691FE93672D757, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x759F299DA10575C2` — Native ID `0x759F299DA10575C2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x759F299DA10575C2`
/// - C++ signature: `BOOL _0x759F299DA10575C2(Entity p0, Hash p1)`
#[doc(alias = "_0x759F299DA10575C2")]
#[doc(alias = "N_0x759F299DA10575C2")]
#[inline]
pub fn _0x759f299da10575c2(p0: Entity, p1: Hash) -> bool {
    invoke(0x759F299DA10575C2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x762C1D88D60CAC6E` — Native ID `0x762C1D88D60CAC6E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x762C1D88D60CAC6E`
/// - C++ signature: `void _0x762C1D88D60CAC6E(Entity p0, int p1)`
#[doc(alias = "_0x762C1D88D60CAC6E")]
#[doc(alias = "N_0x762C1D88D60CAC6E")]
#[inline]
pub fn _0x762c1d88d60cac6e(p0: Entity, p1: i32) {
    invoke(0x762C1D88D60CAC6E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x76C62781469099DD` — Native ID `0x76C62781469099DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x76C62781469099DD`
/// - C++ signature: `void _0x76C62781469099DD(Entity p0)`
#[doc(alias = "_0x76C62781469099DD")]
#[doc(alias = "N_0x76C62781469099DD")]
#[inline]
pub fn _0x76c62781469099dd(p0: Entity) {
    invoke(0x76C62781469099DD, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x778EAF02CB3EEEEB` — Native ID `0x778EAF02CB3EEEEB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x778EAF02CB3EEEEB`
/// - C++ signature: `void _0x778EAF02CB3EEEEB(Entity p0, int p1)`
#[doc(alias = "_0x778EAF02CB3EEEEB")]
#[doc(alias = "N_0x778EAF02CB3EEEEB")]
#[inline]
pub fn _0x778eaf02cb3eeeeb(p0: Entity, p1: i32) {
    invoke(0x778EAF02CB3EEEEB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x78C7A7C05A6882F3` — Native ID `0x78C7A7C05A6882F3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x78C7A7C05A6882F3`
/// - C++ signature: `void _0x78C7A7C05A6882F3(Entity p0, int p1)`
#[doc(alias = "_0x78C7A7C05A6882F3")]
#[doc(alias = "N_0x78C7A7C05A6882F3")]
#[inline]
pub fn _0x78c7a7c05a6882f3(p0: Entity, p1: i32) {
    invoke(0x78C7A7C05A6882F3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x7B4746AD264EF619` — Native ID `0x7B4746AD264EF619` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7B4746AD264EF619`
/// - C++ signature: `Hash _0x7B4746AD264EF619(Entity p0)`
#[doc(alias = "_0x7B4746AD264EF619")]
#[doc(alias = "N_0x7B4746AD264EF619")]
#[inline]
pub fn _0x7b4746ad264ef619(p0: Entity) -> Hash {
    invoke(0x7B4746AD264EF619, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x7C2F08A9C0A19B60` — Native ID `0x7C2F08A9C0A19B60` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7C2F08A9C0A19B60`
/// - C++ signature: `void _0x7C2F08A9C0A19B60(Entity p0)`
#[doc(alias = "_0x7C2F08A9C0A19B60")]
#[doc(alias = "N_0x7C2F08A9C0A19B60")]
#[inline]
pub fn _0x7c2f08a9c0a19b60(p0: Entity) {
    invoke(0x7C2F08A9C0A19B60, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x80307B0A1C8EFD21` — Native ID `0x80307B0A1C8EFD21` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x80307B0A1C8EFD21`
/// - C++ signature: `BOOL _0x80307B0A1C8EFD21(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x80307B0A1C8EFD21")]
#[doc(alias = "N_0x80307B0A1C8EFD21")]
#[inline]
pub fn _0x80307b0a1c8efd21(p0: Entity, p1: bool, p2: bool) -> bool {
    invoke(0x80307B0A1C8EFD21, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x8056C6514B649B62` — Native ID `0x8056C6514B649B62` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8056C6514B649B62`
/// - C++ signature: `BOOL _0x8056C6514B649B62(Entity p0)`
#[doc(alias = "_0x8056C6514B649B62")]
#[doc(alias = "N_0x8056C6514B649B62")]
#[inline]
pub fn _0x8056c6514b649b62(p0: Entity) -> bool {
    invoke(0x8056C6514B649B62, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x809AA2B646E54C41` — Native ID `0x809AA2B646E54C41` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x809AA2B646E54C41`
/// - C++ signature: `BOOL _0x809AA2B646E54C41(Entity p0)`
#[doc(alias = "_0x809AA2B646E54C41")]
#[doc(alias = "N_0x809AA2B646E54C41")]
#[inline]
pub fn _0x809aa2b646e54c41(p0: Entity) -> bool {
    invoke(0x809AA2B646E54C41, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x8260873322470EBB` — Native ID `0x8260873322470EBB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8260873322470EBB`
/// - C++ signature: `void _0x8260873322470EBB(Entity p0, Hash p1, float p2)`
#[doc(alias = "_0x8260873322470EBB")]
#[doc(alias = "N_0x8260873322470EBB")]
#[inline]
pub fn _0x8260873322470ebb(p0: Entity, p1: Hash, p2: f32) {
    invoke(0x8260873322470EBB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x82BB5D1CB8C31D00` — Native ID `0x82BB5D1CB8C31D00` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x82BB5D1CB8C31D00`
/// - C++ signature: `void _0x82BB5D1CB8C31D00(Entity p0)`
#[doc(alias = "_0x82BB5D1CB8C31D00")]
#[doc(alias = "N_0x82BB5D1CB8C31D00")]
#[inline]
pub fn _0x82bb5d1cb8c31d00(p0: Entity) {
    invoke(0x82BB5D1CB8C31D00, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x82DFA1E171C31EAE` — Native ID `0x82DFA1E171C31EAE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x82DFA1E171C31EAE`
/// - C++ signature: `void _0x82DFA1E171C31EAE(Entity p0, Vector3 p1, float p2, float p3, BOOL p4, BOOL p5, BOOL p6)`
#[doc(alias = "_0x82DFA1E171C31EAE")]
#[doc(alias = "N_0x82DFA1E171C31EAE")]
#[inline]
pub fn _0x82dfa1e171c31eae(p0: Entity, p1: Vector3, p2: f32, p3: f32, p4: bool, p5: bool, p6: bool) {
    invoke(0x82DFA1E171C31EAE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `PED::_0x851C5AEB9521BC54` — Native ID `0x851C5AEB9521BC54` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x851C5AEB9521BC54`
/// - C++ signature: `void _0x851C5AEB9521BC54(Entity p0)`
#[doc(alias = "_0x851C5AEB9521BC54")]
#[doc(alias = "N_0x851C5AEB9521BC54")]
#[inline]
pub fn _0x851c5aeb9521bc54(p0: Entity) {
    invoke(0x851C5AEB9521BC54, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x856018E0E00F1318` — Native ID `0x856018E0E00F1318` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x856018E0E00F1318`
/// - C++ signature: `BOOL _0x856018E0E00F1318()`
#[doc(alias = "_0x856018E0E00F1318")]
#[doc(alias = "N_0x856018E0E00F1318")]
#[inline]
pub fn _0x856018e0e00f1318() -> bool {
    invoke(0x856018E0E00F1318, |_| {})
}

/// `PED::_0x8576510E08CD8533` — Native ID `0x8576510E08CD8533` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8576510E08CD8533`
/// - C++ signature: `BOOL _0x8576510E08CD8533(Entity p0, int p1, int p2)`
#[doc(alias = "_0x8576510E08CD8533")]
#[doc(alias = "N_0x8576510E08CD8533")]
#[inline]
pub fn _0x8576510e08cd8533(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x8576510E08CD8533, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x85BB783A449A3082` — Native ID `0x85BB783A449A3082` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x85BB783A449A3082`
/// - C++ signature: `BOOL _0x85BB783A449A3082(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "_0x85BB783A449A3082")]
#[doc(alias = "N_0x85BB783A449A3082")]
#[inline]
pub fn _0x85bb783a449a3082(p0: Entity, p1: Entity, p2: bool) -> bool {
    invoke(0x85BB783A449A3082, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x86791FDDB8F1D6FA` — Native ID `0x86791FDDB8F1D6FA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x86791FDDB8F1D6FA`
/// - C++ signature: `void _0x86791FDDB8F1D6FA(Entity p0, Any p1, BOOL p2)`
#[doc(alias = "_0x86791FDDB8F1D6FA")]
#[doc(alias = "N_0x86791FDDB8F1D6FA")]
#[inline]
pub fn _0x86791fddb8f1d6fa(p0: Entity, p1: Any, p2: bool) {
    invoke(0x86791FDDB8F1D6FA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0x868F9DEF81AE7A46` — Native ID `0x868F9DEF81AE7A46` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x868F9DEF81AE7A46`
/// - C++ signature: `void _0x868F9DEF81AE7A46(Entity p0, int p1)`
#[doc(alias = "_0x868F9DEF81AE7A46")]
#[doc(alias = "N_0x868F9DEF81AE7A46")]
#[inline]
pub fn _0x868f9def81ae7a46(p0: Entity, p1: i32) {
    invoke(0x868F9DEF81AE7A46, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x886750AC410F0141` — Native ID `0x886750AC410F0141` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x886750AC410F0141`
/// - C++ signature: `BOOL _0x886750AC410F0141(Entity p0, Any p1)`
#[doc(alias = "_0x886750AC410F0141")]
#[doc(alias = "N_0x886750AC410F0141")]
#[inline]
pub fn _0x886750ac410f0141(p0: Entity, p1: Any) -> bool {
    invoke(0x886750AC410F0141, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x8CC0BAF364B79654` — Native ID `0x8CC0BAF364B79654` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8CC0BAF364B79654`
/// - C++ signature: `Entity _0x8CC0BAF364B79654(int p0)`
#[doc(alias = "_0x8CC0BAF364B79654")]
#[doc(alias = "N_0x8CC0BAF364B79654")]
#[inline]
pub fn _0x8cc0baf364b79654(p0: i32) -> Entity {
    invoke(0x8CC0BAF364B79654, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x8CC3E571D2F493D1` — Native ID `0x8CC3E571D2F493D1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8CC3E571D2F493D1`
/// - C++ signature: `void _0x8CC3E571D2F493D1(Entity p0, int p1)`
#[doc(alias = "_0x8CC3E571D2F493D1")]
#[doc(alias = "N_0x8CC3E571D2F493D1")]
#[inline]
pub fn _0x8cc3e571d2f493d1(p0: Entity, p1: i32) {
    invoke(0x8CC3E571D2F493D1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x8D486C72956C89A0` — Native ID `0x8D486C72956C89A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8D486C72956C89A0`
/// - C++ signature: `void _0x8D486C72956C89A0(Any p0, Any p1)`
#[doc(alias = "_0x8D486C72956C89A0")]
#[doc(alias = "N_0x8D486C72956C89A0")]
#[inline]
pub fn _0x8d486c72956c89a0(p0: Any, p1: Any) {
    invoke(0x8D486C72956C89A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x8D4CF3094A393F5F` — Native ID `0x8D4CF3094A393F5F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8D4CF3094A393F5F`
/// - C++ signature: `int _0x8D4CF3094A393F5F(Entity p0)`
#[doc(alias = "_0x8D4CF3094A393F5F")]
#[doc(alias = "N_0x8D4CF3094A393F5F")]
#[inline]
pub fn _0x8d4cf3094a393f5f(p0: Entity) -> i32 {
    invoke(0x8D4CF3094A393F5F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x8FF7D24E3A0C8899` — Native ID `0x8FF7D24E3A0C8899` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8FF7D24E3A0C8899`
/// - C++ signature: `void _0x8FF7D24E3A0C8899(Entity p0, int p1)`
#[doc(alias = "_0x8FF7D24E3A0C8899")]
#[doc(alias = "N_0x8FF7D24E3A0C8899")]
#[inline]
pub fn _0x8ff7d24e3a0c8899(p0: Entity, p1: i32) {
    invoke(0x8FF7D24E3A0C8899, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x90274C7480ABFF2E` — Native ID `0x90274C7480ABFF2E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x90274C7480ABFF2E`
/// - C++ signature: `void _0x90274C7480ABFF2E(BOOL p0)`
#[doc(alias = "_0x90274C7480ABFF2E")]
#[doc(alias = "N_0x90274C7480ABFF2E")]
#[inline]
pub fn _0x90274c7480abff2e(p0: bool) {
    invoke(0x90274C7480ABFF2E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x934298353F8068EE` — Native ID `0x934298353F8068EE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x934298353F8068EE`
/// - C++ signature: `void _0x934298353F8068EE(Entity p0, int p1)`
#[doc(alias = "_0x934298353F8068EE")]
#[doc(alias = "N_0x934298353F8068EE")]
#[inline]
pub fn _0x934298353f8068ee(p0: Entity, p1: i32) {
    invoke(0x934298353F8068EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x93FD186DEF384C9D` — Native ID `0x93FD186DEF384C9D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x93FD186DEF384C9D`
/// - C++ signature: `void _0x93FD186DEF384C9D(Entity p0, int p1)`
#[doc(alias = "_0x93FD186DEF384C9D")]
#[doc(alias = "N_0x93FD186DEF384C9D")]
#[inline]
pub fn _0x93fd186def384c9d(p0: Entity, p1: i32) {
    invoke(0x93FD186DEF384C9D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x941D764977A4B9B6` — Native ID `0x941D764977A4B9B6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x941D764977A4B9B6`
/// - C++ signature: `BOOL _0x941D764977A4B9B6(Hash p0)`
#[doc(alias = "_0x941D764977A4B9B6")]
#[doc(alias = "N_0x941D764977A4B9B6")]
#[inline]
pub fn _0x941d764977a4b9b6(p0: Hash) -> bool {
    invoke(0x941D764977A4B9B6, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x966C42A658E1B4E8` — Native ID `0x966C42A658E1B4E8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x966C42A658E1B4E8`
/// - C++ signature: `void _0x966C42A658E1B4E8(Entity p0, float p1)`
#[doc(alias = "_0x966C42A658E1B4E8")]
#[doc(alias = "N_0x966C42A658E1B4E8")]
#[inline]
pub fn _0x966c42a658e1b4e8(p0: Entity, p1: f32) {
    invoke(0x966C42A658E1B4E8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x98BD55FC51470162` — Native ID `0x98BD55FC51470162` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x98BD55FC51470162`
/// - C++ signature: `void _0x98BD55FC51470162(Entity p0, Hash p1)`
#[doc(alias = "_0x98BD55FC51470162")]
#[doc(alias = "N_0x98BD55FC51470162")]
#[inline]
pub fn _0x98bd55fc51470162(p0: Entity, p1: Hash) {
    invoke(0x98BD55FC51470162, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x98CB030ADFD471EF` — Native ID `0x98CB030ADFD471EF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x98CB030ADFD471EF`
/// - C++ signature: `void _0x98CB030ADFD471EF(BOOL p0)`
#[doc(alias = "_0x98CB030ADFD471EF")]
#[doc(alias = "N_0x98CB030ADFD471EF")]
#[inline]
pub fn _0x98cb030adfd471ef(p0: bool) {
    invoke(0x98CB030ADFD471EF, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x98EC55ADF4C56654` — Native ID `0x98EC55ADF4C56654` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x98EC55ADF4C56654`
/// - C++ signature: `void _0x98EC55ADF4C56654(Entity p0)`
#[doc(alias = "_0x98EC55ADF4C56654")]
#[doc(alias = "N_0x98EC55ADF4C56654")]
#[inline]
pub fn _0x98ec55adf4c56654(p0: Entity) {
    invoke(0x98EC55ADF4C56654, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x99493085D9FE3483` — Native ID `0x99493085D9FE3483` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x99493085D9FE3483`
/// - C++ signature: `void _0x99493085D9FE3483(float p0)`
#[doc(alias = "_0x99493085D9FE3483")]
#[doc(alias = "N_0x99493085D9FE3483")]
#[inline]
pub fn _0x99493085d9fe3483(p0: f32) {
    invoke(0x99493085D9FE3483, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0x9B018BA07C9BDEA3` — Native ID `0x9B018BA07C9BDEA3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9B018BA07C9BDEA3`
/// - C++ signature: `BOOL _0x9B018BA07C9BDEA3(Entity p0, int p1)`
#[doc(alias = "_0x9B018BA07C9BDEA3")]
#[doc(alias = "N_0x9B018BA07C9BDEA3")]
#[inline]
pub fn _0x9b018ba07c9bdea3(p0: Entity, p1: i32) -> bool {
    invoke(0x9B018BA07C9BDEA3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x9BA014F6206A6627` — Native ID `0x9BA014F6206A6627` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9BA014F6206A6627`
/// - C++ signature: `void _0x9BA014F6206A6627(Entity p0, int p1)`
#[doc(alias = "_0x9BA014F6206A6627")]
#[doc(alias = "N_0x9BA014F6206A6627")]
#[inline]
pub fn _0x9ba014f6206a6627(p0: Entity, p1: i32) {
    invoke(0x9BA014F6206A6627, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x9DE5C2D4763927E9` — Native ID `0x9DE5C2D4763927E9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9DE5C2D4763927E9`
/// - C++ signature: `void _0x9DE5C2D4763927E9(Entity p0, Any p1)`
#[doc(alias = "_0x9DE5C2D4763927E9")]
#[doc(alias = "N_0x9DE5C2D4763927E9")]
#[inline]
pub fn _0x9de5c2d4763927e9(p0: Entity, p1: Any) {
    invoke(0x9DE5C2D4763927E9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0x9F5C423BCDBE8347` — Native ID `0x9F5C423BCDBE8347` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9F5C423BCDBE8347`
/// - C++ signature: `BOOL _0x9F5C423BCDBE8347(Entity p0, int p1)`
#[doc(alias = "_0x9F5C423BCDBE8347")]
#[doc(alias = "N_0x9F5C423BCDBE8347")]
#[inline]
pub fn _0x9f5c423bcdbe8347(p0: Entity, p1: i32) -> bool {
    invoke(0x9F5C423BCDBE8347, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xA037B6BDB9712179` — Native ID `0xA037B6BDB9712179` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA037B6BDB9712179`
/// - C++ signature: `BOOL _0xA037B6BDB9712179(Entity p0, int p1)`
#[doc(alias = "_0xA037B6BDB9712179")]
#[doc(alias = "N_0xA037B6BDB9712179")]
#[inline]
pub fn _0xa037b6bdb9712179(p0: Entity, p1: i32) -> bool {
    invoke(0xA037B6BDB9712179, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xA0A8E2F9BB2F0509` — Native ID `0xA0A8E2F9BB2F0509` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA0A8E2F9BB2F0509`
/// - C++ signature: `int _0xA0A8E2F9BB2F0509(int p0)`
#[doc(alias = "_0xA0A8E2F9BB2F0509")]
#[doc(alias = "N_0xA0A8E2F9BB2F0509")]
#[inline]
pub fn _0xa0a8e2f9bb2f0509(p0: i32) -> i32 {
    invoke(0xA0A8E2F9BB2F0509, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xA1607A446D5B2865` — Native ID `0xA1607A446D5B2865` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA1607A446D5B2865`
/// - C++ signature: `Any _0xA1607A446D5B2865(Hash p0)`
#[doc(alias = "_0xA1607A446D5B2865")]
#[doc(alias = "N_0xA1607A446D5B2865")]
#[inline]
pub fn _0xa1607a446d5b2865(p0: Hash) -> Any {
    invoke(0xA1607A446D5B2865, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xA21A9B863500F9D0` — Native ID `0xA21A9B863500F9D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA21A9B863500F9D0`
/// - C++ signature: `void _0xA21A9B863500F9D0(Entity p0)`
#[doc(alias = "_0xA21A9B863500F9D0")]
#[doc(alias = "N_0xA21A9B863500F9D0")]
#[inline]
pub fn _0xa21a9b863500f9d0(p0: Entity) {
    invoke(0xA21A9B863500F9D0, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xA2EC0942BAD52D3C` — Native ID `0xA2EC0942BAD52D3C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA2EC0942BAD52D3C`
/// - C++ signature: `void _0xA2EC0942BAD52D3C(Entity p0, Hash p1)`
#[doc(alias = "_0xA2EC0942BAD52D3C")]
#[doc(alias = "N_0xA2EC0942BAD52D3C")]
#[inline]
pub fn _0xa2ec0942bad52d3c(p0: Entity, p1: Hash) {
    invoke(0xA2EC0942BAD52D3C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xA43BF4BA172830DA` — Native ID `0xA43BF4BA172830DA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA43BF4BA172830DA`
/// - C++ signature: `Entity _0xA43BF4BA172830DA(Any p0, int p1)`
#[doc(alias = "_0xA43BF4BA172830DA")]
#[doc(alias = "N_0xA43BF4BA172830DA")]
#[inline]
pub fn _0xa43bf4ba172830da(p0: Any, p1: i32) -> Entity {
    invoke(0xA43BF4BA172830DA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xA57AD1B55EB4E1D8` — Native ID `0xA57AD1B55EB4E1D8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA57AD1B55EB4E1D8`
/// - C++ signature: `void _0xA57AD1B55EB4E1D8(Entity p0, int p1)`
#[doc(alias = "_0xA57AD1B55EB4E1D8")]
#[doc(alias = "N_0xA57AD1B55EB4E1D8")]
#[inline]
pub fn _0xa57ad1b55eb4e1d8(p0: Entity, p1: i32) {
    invoke(0xA57AD1B55EB4E1D8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xA5A0127C4208D043` — Native ID `0xA5A0127C4208D043` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA5A0127C4208D043`
/// - C++ signature: `BOOL _0xA5A0127C4208D043(Entity p0, int p1)`
#[doc(alias = "_0xA5A0127C4208D043")]
#[doc(alias = "N_0xA5A0127C4208D043")]
#[inline]
pub fn _0xa5a0127c4208d043(p0: Entity, p1: i32) -> bool {
    invoke(0xA5A0127C4208D043, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xA5E119F695244DFB` — Native ID `0xA5E119F695244DFB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA5E119F695244DFB`
/// - C++ signature: `void _0xA5E119F695244DFB(int p0)`
#[doc(alias = "_0xA5E119F695244DFB")]
#[doc(alias = "N_0xA5E119F695244DFB")]
#[inline]
pub fn _0xa5e119f695244dfb(p0: i32) {
    invoke(0xA5E119F695244DFB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xA61F8F084BE6748A` — Native ID `0xA61F8F084BE6748A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA61F8F084BE6748A`
/// - C++ signature: `void _0xA61F8F084BE6748A(Entity p0)`
#[doc(alias = "_0xA61F8F084BE6748A")]
#[doc(alias = "N_0xA61F8F084BE6748A")]
#[inline]
pub fn _0xa61f8f084be6748a(p0: Entity) {
    invoke(0xA61F8F084BE6748A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xA65A49DF750B91AE` — Native ID `0xA65A49DF750B91AE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA65A49DF750B91AE`
/// - C++ signature: `void _0xA65A49DF750B91AE(Entity p0, int p1)`
#[doc(alias = "_0xA65A49DF750B91AE")]
#[doc(alias = "N_0xA65A49DF750B91AE")]
#[inline]
pub fn _0xa65a49df750b91ae(p0: Entity, p1: i32) {
    invoke(0xA65A49DF750B91AE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xA65DE3A60F3447F0` — Native ID `0xA65DE3A60F3447F0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA65DE3A60F3447F0`
/// - C++ signature: `void _0xA65DE3A60F3447F0(Entity p0, int p1, int p2, BOOL p3)`
#[doc(alias = "_0xA65DE3A60F3447F0")]
#[doc(alias = "N_0xA65DE3A60F3447F0")]
#[inline]
pub fn _0xa65de3a60f3447f0(p0: Entity, p1: i32, p2: i32, p3: bool) {
    invoke(0xA65DE3A60F3447F0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0xA82B4234B92EEF97` — Native ID `0xA82B4234B92EEF97` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA82B4234B92EEF97`
/// - C++ signature: `BOOL _0xA82B4234B92EEF97(Entity p0, Entity p1, int p2, float p3)`
#[doc(alias = "_0xA82B4234B92EEF97")]
#[doc(alias = "N_0xA82B4234B92EEF97")]
#[inline]
pub fn _0xa82b4234b92eef97(p0: Entity, p1: Entity, p2: i32, p3: f32) -> bool {
    invoke(0xA82B4234B92EEF97, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0xA87E58867CC7A463` — Native ID `0xA87E58867CC7A463` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA87E58867CC7A463`
/// - C++ signature: `void _0xA87E58867CC7A463(Entity p0)`
#[doc(alias = "_0xA87E58867CC7A463")]
#[doc(alias = "N_0xA87E58867CC7A463")]
#[inline]
pub fn _0xa87e58867cc7a463(p0: Entity) {
    invoke(0xA87E58867CC7A463, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xAB23D30A68850FA4` — Native ID `0xAB23D30A68850FA4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAB23D30A68850FA4`
/// - C++ signature: `void _0xAB23D30A68850FA4(Entity p0)`
#[doc(alias = "_0xAB23D30A68850FA4")]
#[doc(alias = "N_0xAB23D30A68850FA4")]
#[inline]
pub fn _0xab23d30a68850fa4(p0: Entity) {
    invoke(0xAB23D30A68850FA4, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xACB7F5570B7A3CA0` — Native ID `0xACB7F5570B7A3CA0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xACB7F5570B7A3CA0`
/// - C++ signature: `void _0xACB7F5570B7A3CA0(int p0)`
#[doc(alias = "_0xACB7F5570B7A3CA0")]
#[doc(alias = "N_0xACB7F5570B7A3CA0")]
#[inline]
pub fn _0xacb7f5570b7a3ca0(p0: i32) {
    invoke(0xACB7F5570B7A3CA0, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xACC25696A15377DC` — Native ID `0xACC25696A15377DC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xACC25696A15377DC`
/// - C++ signature: `void _0xACC25696A15377DC(Entity p0, Entity p1, int p2)`
#[doc(alias = "_0xACC25696A15377DC")]
#[doc(alias = "N_0xACC25696A15377DC")]
#[inline]
pub fn _0xacc25696a15377dc(p0: Entity, p1: Entity, p2: i32) {
    invoke(0xACC25696A15377DC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xAD99F2BEBF0B1BA8` — Native ID `0xAD99F2BEBF0B1BA8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAD99F2BEBF0B1BA8`
/// - C++ signature: `BOOL _0xAD99F2BEBF0B1BA8(int p0)`
#[doc(alias = "_0xAD99F2BEBF0B1BA8")]
#[doc(alias = "N_0xAD99F2BEBF0B1BA8")]
#[inline]
pub fn _0xad99f2bebf0b1ba8(p0: i32) -> bool {
    invoke(0xAD99F2BEBF0B1BA8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xAFD758C5B0C02604` — Native ID `0xAFD758C5B0C02604` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAFD758C5B0C02604`
/// - C++ signature: `void _0xAFD758C5B0C02604(Entity p0, Hash p1)`
#[doc(alias = "_0xAFD758C5B0C02604")]
#[doc(alias = "N_0xAFD758C5B0C02604")]
#[inline]
pub fn _0xafd758c5b0c02604(p0: Entity, p1: Hash) {
    invoke(0xAFD758C5B0C02604, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xB02B860C01D73770` — Native ID `0xB02B860C01D73770` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB02B860C01D73770`
/// - C++ signature: `BOOL _0xB02B860C01D73770(int p0)`
#[doc(alias = "_0xB02B860C01D73770")]
#[doc(alias = "N_0xB02B860C01D73770")]
#[inline]
pub fn _0xb02b860c01d73770(p0: i32) -> bool {
    invoke(0xB02B860C01D73770, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xB1F8CF64CD9B6CBB` — Native ID `0xB1F8CF64CD9B6CBB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB1F8CF64CD9B6CBB`
/// - C++ signature: `void _0xB1F8CF64CD9B6CBB(Entity p0)`
#[doc(alias = "_0xB1F8CF64CD9B6CBB")]
#[doc(alias = "N_0xB1F8CF64CD9B6CBB")]
#[inline]
pub fn _0xb1f8cf64cd9b6cbb(p0: Entity) {
    invoke(0xB1F8CF64CD9B6CBB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xB296653CEE857CE8` — Native ID `0xB296653CEE857CE8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB296653CEE857CE8`
/// - C++ signature: `void _0xB296653CEE857CE8(Entity p0, BOOL p1)`
#[doc(alias = "_0xB296653CEE857CE8")]
#[doc(alias = "N_0xB296653CEE857CE8")]
#[inline]
pub fn _0xb296653cee857ce8(p0: Entity, p1: bool) {
    invoke(0xB296653CEE857CE8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xB31DFDF237EA0F9A` — Native ID `0xB31DFDF237EA0F9A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB31DFDF237EA0F9A`
/// - C++ signature: `void _0xB31DFDF237EA0F9A(Entity p0, int p1, Any p2)`
#[doc(alias = "_0xB31DFDF237EA0F9A")]
#[doc(alias = "N_0xB31DFDF237EA0F9A")]
#[inline]
pub fn _0xb31dfdf237ea0f9a(p0: Entity, p1: i32, p2: Any) {
    invoke(0xB31DFDF237EA0F9A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xB35BDC5ED8786CF9` — Native ID `0xB35BDC5ED8786CF9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB35BDC5ED8786CF9`
/// - C++ signature: `BOOL _0xB35BDC5ED8786CF9(Entity p0)`
#[doc(alias = "_0xB35BDC5ED8786CF9")]
#[doc(alias = "N_0xB35BDC5ED8786CF9")]
#[inline]
pub fn _0xb35bdc5ed8786cf9(p0: Entity) -> bool {
    invoke(0xB35BDC5ED8786CF9, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xB43236C66B9511CB` — Native ID `0xB43236C66B9511CB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB43236C66B9511CB`
/// - C++ signature: `void _0xB43236C66B9511CB(int p0, int p1)`
#[doc(alias = "_0xB43236C66B9511CB")]
#[doc(alias = "N_0xB43236C66B9511CB")]
#[inline]
pub fn _0xb43236c66b9511cb(p0: i32, p1: i32) {
    invoke(0xB43236C66B9511CB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xB5A5A173743AAAFC` — Native ID `0xB5A5A173743AAAFC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB5A5A173743AAAFC`
/// - C++ signature: `void _0xB5A5A173743AAAFC(Hash p0, Any p1)`
#[doc(alias = "_0xB5A5A173743AAAFC")]
#[doc(alias = "N_0xB5A5A173743AAAFC")]
#[inline]
pub fn _0xb5a5a173743aaafc(p0: Hash, p1: Any) {
    invoke(0xB5A5A173743AAAFC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xB60F8316E79B116D` — Native ID `0xB60F8316E79B116D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB60F8316E79B116D`
/// - C++ signature: `void _0xB60F8316E79B116D(Entity p0, BOOL p1)`
#[doc(alias = "_0xB60F8316E79B116D")]
#[doc(alias = "N_0xB60F8316E79B116D")]
#[inline]
pub fn _0xb60f8316e79b116d(p0: Entity, p1: bool) {
    invoke(0xB60F8316E79B116D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xB666544A553F11C4` — Native ID `0xB666544A553F11C4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB666544A553F11C4`
/// - C++ signature: `void _0xB666544A553F11C4(Entity p0, Entity p1)`
#[doc(alias = "_0xB666544A553F11C4")]
#[doc(alias = "N_0xB666544A553F11C4")]
#[inline]
pub fn _0xb666544a553f11c4(p0: Entity, p1: Entity) {
    invoke(0xB666544A553F11C4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xB715BE854CEFEE53` — Native ID `0xB715BE854CEFEE53` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB715BE854CEFEE53`
/// - C++ signature: `void _0xB715BE854CEFEE53(int p0)`
#[doc(alias = "_0xB715BE854CEFEE53")]
#[doc(alias = "N_0xB715BE854CEFEE53")]
#[inline]
pub fn _0xb715be854cefee53(p0: i32) {
    invoke(0xB715BE854CEFEE53, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xB7E47CDFD0425CF1` — Native ID `0xB7E47CDFD0425CF1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB7E47CDFD0425CF1`
/// - C++ signature: `void _0xB7E47CDFD0425CF1(int p0)`
#[doc(alias = "_0xB7E47CDFD0425CF1")]
#[doc(alias = "N_0xB7E47CDFD0425CF1")]
#[inline]
pub fn _0xb7e47cdfd0425cf1(p0: i32) {
    invoke(0xB7E47CDFD0425CF1, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xB80152FBA17FCA26` — Native ID `0xB80152FBA17FCA26` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB80152FBA17FCA26`
/// - C++ signature: `void _0xB80152FBA17FCA26(Entity p0)`
#[doc(alias = "_0xB80152FBA17FCA26")]
#[doc(alias = "N_0xB80152FBA17FCA26")]
#[inline]
pub fn _0xb80152fba17fca26(p0: Entity) {
    invoke(0xB80152FBA17FCA26, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xB81803F7C1D71069` — Native ID `0xB81803F7C1D71069` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB81803F7C1D71069`
/// - C++ signature: `void _0xB81803F7C1D71069(Entity p0)`
#[doc(alias = "_0xB81803F7C1D71069")]
#[doc(alias = "N_0xB81803F7C1D71069")]
#[inline]
pub fn _0xb81803f7c1d71069(p0: Entity) {
    invoke(0xB81803F7C1D71069, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xB8BE88D853EF6F30` — Native ID `0xB8BE88D853EF6F30` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB8BE88D853EF6F30`
/// - C++ signature: `void _0xB8BE88D853EF6F30(int p0, Any p1)`
#[doc(alias = "_0xB8BE88D853EF6F30")]
#[doc(alias = "N_0xB8BE88D853EF6F30")]
#[inline]
pub fn _0xb8be88d853ef6f30(p0: i32, p1: Any) {
    invoke(0xB8BE88D853EF6F30, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xB91B80B6976DC1F1` — Native ID `0xB91B80B6976DC1F1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB91B80B6976DC1F1`
/// - C++ signature: `float _0xB91B80B6976DC1F1(Entity p0)`
#[doc(alias = "_0xB91B80B6976DC1F1")]
#[doc(alias = "N_0xB91B80B6976DC1F1")]
#[inline]
pub fn _0xb91b80b6976dc1f1(p0: Entity) -> f32 {
    invoke(0xB91B80B6976DC1F1, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xB9779FC2E144E599` — Native ID `0xB9779FC2E144E599` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB9779FC2E144E599`
/// - C++ signature: `void _0xB9779FC2E144E599(int p0, BOOL p1)`
#[doc(alias = "_0xB9779FC2E144E599")]
#[doc(alias = "N_0xB9779FC2E144E599")]
#[inline]
pub fn _0xb9779fc2e144e599(p0: i32, p1: bool) {
    invoke(0xB9779FC2E144E599, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xB9C4B7B3F8775C43` — Native ID `0xB9C4B7B3F8775C43` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB9C4B7B3F8775C43`
/// - C++ signature: `void _0xB9C4B7B3F8775C43(int p0)`
#[doc(alias = "_0xB9C4B7B3F8775C43")]
#[doc(alias = "N_0xB9C4B7B3F8775C43")]
#[inline]
pub fn _0xb9c4b7b3f8775c43(p0: i32) {
    invoke(0xB9C4B7B3F8775C43, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xBA5FD42BD0178906` — Native ID `0xBA5FD42BD0178906` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBA5FD42BD0178906`
/// - C++ signature: `void _0xBA5FD42BD0178906(Entity p0)`
#[doc(alias = "_0xBA5FD42BD0178906")]
#[doc(alias = "N_0xBA5FD42BD0178906")]
#[inline]
pub fn _0xba5fd42bd0178906(p0: Entity) {
    invoke(0xBA5FD42BD0178906, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xBA8FE47081B718C3` — Native ID `0xBA8FE47081B718C3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBA8FE47081B718C3`
/// - C++ signature: `void _0xBA8FE47081B718C3(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "_0xBA8FE47081B718C3")]
#[doc(alias = "N_0xBA8FE47081B718C3")]
#[inline]
pub fn _0xba8fe47081b718c3(p0: Entity, p1: Entity, p2: bool) {
    invoke(0xBA8FE47081B718C3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xBAC8226ED3D4F272` — Native ID `0xBAC8226ED3D4F272` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBAC8226ED3D4F272`
/// - C++ signature: `BOOL _0xBAC8226ED3D4F272(Any p0)`
#[doc(alias = "_0xBAC8226ED3D4F272")]
#[doc(alias = "N_0xBAC8226ED3D4F272")]
#[inline]
pub fn _0xbac8226ed3d4f272(p0: Any) -> bool {
    invoke(0xBAC8226ED3D4F272, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xBB571B3FB0D89FC1` — Native ID `0xBB571B3FB0D89FC1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBB571B3FB0D89FC1`
/// - C++ signature: `void _0xBB571B3FB0D89FC1(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xBB571B3FB0D89FC1")]
#[doc(alias = "N_0xBB571B3FB0D89FC1")]
#[inline]
pub fn _0xbb571b3fb0d89fc1(p0: Entity, p1: i32, p2: bool) {
    invoke(0xBB571B3FB0D89FC1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xBC408BA01CA9B0AA` — Native ID `0xBC408BA01CA9B0AA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBC408BA01CA9B0AA`
/// - C++ signature: `int _0xBC408BA01CA9B0AA(Entity p0)`
#[doc(alias = "_0xBC408BA01CA9B0AA")]
#[doc(alias = "N_0xBC408BA01CA9B0AA")]
#[inline]
pub fn _0xbc408ba01ca9b0aa(p0: Entity) -> i32 {
    invoke(0xBC408BA01CA9B0AA, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xBE805B0AA4322FE8` — Native ID `0xBE805B0AA4322FE8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBE805B0AA4322FE8`
/// - C++ signature: `void _0xBE805B0AA4322FE8(Entity p0)`
#[doc(alias = "_0xBE805B0AA4322FE8")]
#[doc(alias = "N_0xBE805B0AA4322FE8")]
#[inline]
pub fn _0xbe805b0aa4322fe8(p0: Entity) {
    invoke(0xBE805B0AA4322FE8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xBE80DABA3149E5B4` — Native ID `0xBE80DABA3149E5B4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBE80DABA3149E5B4`
/// - C++ signature: `BOOL _0xBE80DABA3149E5B4(Entity p0, Entity p1)`
#[doc(alias = "_0xBE80DABA3149E5B4")]
#[doc(alias = "N_0xBE80DABA3149E5B4")]
#[inline]
pub fn _0xbe80daba3149e5b4(p0: Entity, p1: Entity) -> bool {
    invoke(0xBE80DABA3149E5B4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xBF02DDDA499ADDB5` — Native ID `0xBF02DDDA499ADDB5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF02DDDA499ADDB5`
/// - C++ signature: `void _0xBF02DDDA499ADDB5(Entity p0, float p1)`
#[doc(alias = "_0xBF02DDDA499ADDB5")]
#[doc(alias = "N_0xBF02DDDA499ADDB5")]
#[inline]
pub fn _0xbf02ddda499addb5(p0: Entity, p1: f32) {
    invoke(0xBF02DDDA499ADDB5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xBF113FA5B6CEF325` — Native ID `0xBF113FA5B6CEF325` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF113FA5B6CEF325`
/// - C++ signature: `void _0xBF113FA5B6CEF325(Entity p0, BOOL p1)`
#[doc(alias = "_0xBF113FA5B6CEF325")]
#[doc(alias = "N_0xBF113FA5B6CEF325")]
#[inline]
pub fn _0xbf113fa5b6cef325(p0: Entity, p1: bool) {
    invoke(0xBF113FA5B6CEF325, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xBF2AA3CD5056E70C` — Native ID `0xBF2AA3CD5056E70C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF2AA3CD5056E70C`
/// - C++ signature: `Hash _0xBF2AA3CD5056E70C(Entity p0)`
#[doc(alias = "_0xBF2AA3CD5056E70C")]
#[doc(alias = "N_0xBF2AA3CD5056E70C")]
#[inline]
pub fn _0xbf2aa3cd5056e70c(p0: Entity) -> Hash {
    invoke(0xBF2AA3CD5056E70C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xBF558117C8A3D062` — Native ID `0xBF558117C8A3D062` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF558117C8A3D062`
/// - C++ signature: `BOOL _0xBF558117C8A3D062(Entity p0)`
#[doc(alias = "_0xBF558117C8A3D062")]
#[doc(alias = "N_0xBF558117C8A3D062")]
#[inline]
pub fn _0xbf558117c8a3d062(p0: Entity) -> bool {
    invoke(0xBF558117C8A3D062, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xBFAF3D9680FAF84A` — Native ID `0xBFAF3D9680FAF84A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBFAF3D9680FAF84A`
/// - C++ signature: `void _0xBFAF3D9680FAF84A(Entity p0, BOOL p1)`
#[doc(alias = "_0xBFAF3D9680FAF84A")]
#[doc(alias = "N_0xBFAF3D9680FAF84A")]
#[inline]
pub fn _0xbfaf3d9680faf84a(p0: Entity, p1: bool) {
    invoke(0xBFAF3D9680FAF84A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xC1ADE66288E969C9` — Native ID `0xC1ADE66288E969C9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC1ADE66288E969C9`
/// - C++ signature: `void _0xC1ADE66288E969C9(Entity p0, Hash p1)`
#[doc(alias = "_0xC1ADE66288E969C9")]
#[doc(alias = "N_0xC1ADE66288E969C9")]
#[inline]
pub fn _0xc1ade66288e969c9(p0: Entity, p1: Hash) {
    invoke(0xC1ADE66288E969C9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xC3A8018F37C83A00` — Native ID `0xC3A8018F37C83A00` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC3A8018F37C83A00`
/// - C++ signature: `Any _0xC3A8018F37C83A00(Any p0, Vector3 p1, float p2, BOOL p3, BOOL p4, Any p5, Any p6, int p7, BOOL p8, Entity p9, int p10)`
#[doc(alias = "_0xC3A8018F37C83A00")]
#[doc(alias = "N_0xC3A8018F37C83A00")]
#[inline]
pub fn _0xc3a8018f37c83a00(p0: Any, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: Any, p6: Any, p7: i32, p8: bool, p9: Entity, p10: i32) -> Any {
    invoke(0xC3A8018F37C83A00, |args| {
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
    })
}

/// `PED::_0xC50B713D7C403882` — Native ID `0xC50B713D7C403882` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC50B713D7C403882`
/// - C++ signature: `BOOL _0xC50B713D7C403882(Entity p0, Any p1, Any p2)`
#[doc(alias = "_0xC50B713D7C403882")]
#[doc(alias = "N_0xC50B713D7C403882")]
#[inline]
pub fn _0xc50b713d7c403882(p0: Entity, p1: Any, p2: Any) -> bool {
    invoke(0xC50B713D7C403882, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xC5F52DB2A1AC9E26` — Native ID `0xC5F52DB2A1AC9E26` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC5F52DB2A1AC9E26`
/// - C++ signature: `void _0xC5F52DB2A1AC9E26()`
#[doc(alias = "_0xC5F52DB2A1AC9E26")]
#[doc(alias = "N_0xC5F52DB2A1AC9E26")]
#[inline]
pub fn _0xc5f52db2a1ac9e26() {
    invoke(0xC5F52DB2A1AC9E26, |_| {})
}

/// `PED::_0xC70D608404473FE8` — Native ID `0xC70D608404473FE8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC70D608404473FE8`
/// - C++ signature: `int _0xC70D608404473FE8(Entity p0)`
#[doc(alias = "_0xC70D608404473FE8")]
#[doc(alias = "N_0xC70D608404473FE8")]
#[inline]
pub fn _0xc70d608404473fe8(p0: Entity) -> i32 {
    invoke(0xC70D608404473FE8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xC753288C9B024633` — Native ID `0xC753288C9B024633` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC753288C9B024633`
/// - C++ signature: `void _0xC753288C9B024633(Entity p0, Entity p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xC753288C9B024633")]
#[doc(alias = "N_0xC753288C9B024633")]
#[inline]
pub fn _0xc753288c9b024633(p0: Entity, p1: Entity, p2: bool, p3: bool) {
    invoke(0xC753288C9B024633, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0xC9B528B5CB1222A6` — Native ID `0xC9B528B5CB1222A6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC9B528B5CB1222A6`
/// - C++ signature: `void _0xC9B528B5CB1222A6(Entity p0, Any p1)`
#[doc(alias = "_0xC9B528B5CB1222A6")]
#[doc(alias = "N_0xC9B528B5CB1222A6")]
#[inline]
pub fn _0xc9b528b5cb1222a6(p0: Entity, p1: Any) {
    invoke(0xC9B528B5CB1222A6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xCA018921C3D2107A` — Native ID `0xCA018921C3D2107A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCA018921C3D2107A`
/// - C++ signature: `BOOL _0xCA018921C3D2107A(Entity p0)`
#[doc(alias = "_0xCA018921C3D2107A")]
#[doc(alias = "N_0xCA018921C3D2107A")]
#[inline]
pub fn _0xca018921c3d2107a(p0: Entity) -> bool {
    invoke(0xCA018921C3D2107A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xCAFD8DEBD7A755B7` — Native ID `0xCAFD8DEBD7A755B7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCAFD8DEBD7A755B7`
/// - C++ signature: `BOOL _0xCAFD8DEBD7A755B7(int p0)`
#[doc(alias = "_0xCAFD8DEBD7A755B7")]
#[doc(alias = "N_0xCAFD8DEBD7A755B7")]
#[inline]
pub fn _0xcafd8debd7a755b7(p0: i32) -> bool {
    invoke(0xCAFD8DEBD7A755B7, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xCC6FFA99B91E0EFC` — Native ID `0xCC6FFA99B91E0EFC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCC6FFA99B91E0EFC`
/// - C++ signature: `void _0xCC6FFA99B91E0EFC(Entity p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xCC6FFA99B91E0EFC")]
#[doc(alias = "N_0xCC6FFA99B91E0EFC")]
#[inline]
pub fn _0xcc6ffa99b91e0efc(p0: Entity, p1: i32, p2: bool, p3: bool) {
    invoke(0xCC6FFA99B91E0EFC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0xCD6103EB2469194B` — Native ID `0xCD6103EB2469194B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCD6103EB2469194B`
/// - C++ signature: `BOOL _0xCD6103EB2469194B()`
#[doc(alias = "_0xCD6103EB2469194B")]
#[doc(alias = "N_0xCD6103EB2469194B")]
#[inline]
pub fn _0xcd6103eb2469194b() -> bool {
    invoke(0xCD6103EB2469194B, |_| {})
}

/// `PED::_0xCE9DC6B2D62696E0` — Native ID `0xCE9DC6B2D62696E0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCE9DC6B2D62696E0`
/// - C++ signature: `BOOL _0xCE9DC6B2D62696E0(Entity p0)`
#[doc(alias = "_0xCE9DC6B2D62696E0")]
#[doc(alias = "N_0xCE9DC6B2D62696E0")]
#[inline]
pub fn _0xce9dc6b2d62696e0(p0: Entity) -> bool {
    invoke(0xCE9DC6B2D62696E0, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xCF589DFC76C97EBE` — Native ID `0xCF589DFC76C97EBE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCF589DFC76C97EBE`
/// - C++ signature: `void _0xCF589DFC76C97EBE(Entity p0, int p1)`
#[doc(alias = "_0xCF589DFC76C97EBE")]
#[doc(alias = "N_0xCF589DFC76C97EBE")]
#[inline]
pub fn _0xcf589dfc76c97ebe(p0: Entity, p1: i32) {
    invoke(0xCF589DFC76C97EBE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xCF902F3C2A90438D` — Native ID `0xCF902F3C2A90438D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCF902F3C2A90438D`
/// - C++ signature: `Any _0xCF902F3C2A90438D(int p0, Vector3 p1, float p2, BOOL p3, BOOL p4, BOOL p5, Any p6, BOOL p7, float p8, Any p9, int p10)`
#[doc(alias = "_0xCF902F3C2A90438D")]
#[doc(alias = "N_0xCF902F3C2A90438D")]
#[inline]
pub fn _0xcf902f3c2a90438d(p0: i32, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: bool, p6: Any, p7: bool, p8: f32, p9: Any, p10: i32) -> Any {
    invoke(0xCF902F3C2A90438D, |args| {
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
    })
}

/// `PED::_0xCFA7227120B4BF6D` — Native ID `0xCFA7227120B4BF6D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCFA7227120B4BF6D`
/// - C++ signature: `BOOL _0xCFA7227120B4BF6D(Entity p0, int p1)`
#[doc(alias = "_0xCFA7227120B4BF6D")]
#[doc(alias = "N_0xCFA7227120B4BF6D")]
#[inline]
pub fn _0xcfa7227120b4bf6d(p0: Entity, p1: i32) -> bool {
    invoke(0xCFA7227120B4BF6D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xCFD4D778F92C407C` — Native ID `0xCFD4D778F92C407C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCFD4D778F92C407C`
/// - C++ signature: `void _0xCFD4D778F92C407C(Entity p0)`
#[doc(alias = "_0xCFD4D778F92C407C")]
#[doc(alias = "N_0xCFD4D778F92C407C")]
#[inline]
pub fn _0xcfd4d778f92c407c(p0: Entity) {
    invoke(0xCFD4D778F92C407C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD02624B2F79FC723` — Native ID `0xD02624B2F79FC723` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD02624B2F79FC723`
/// - C++ signature: `int _0xD02624B2F79FC723(Entity p0)`
#[doc(alias = "_0xD02624B2F79FC723")]
#[doc(alias = "N_0xD02624B2F79FC723")]
#[inline]
pub fn _0xd02624b2f79fc723(p0: Entity) -> i32 {
    invoke(0xD02624B2F79FC723, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD067A1AF27B1112F` — Native ID `0xD067A1AF27B1112F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD067A1AF27B1112F`
/// - C++ signature: `Entity _0xD067A1AF27B1112F(Any p0)`
#[doc(alias = "_0xD067A1AF27B1112F")]
#[doc(alias = "N_0xD067A1AF27B1112F")]
#[inline]
pub fn _0xd067a1af27b1112f(p0: Any) -> Entity {
    invoke(0xD067A1AF27B1112F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD1E1C64DF6DEA04F` — Native ID `0xD1E1C64DF6DEA04F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD1E1C64DF6DEA04F`
/// - C++ signature: `void _0xD1E1C64DF6DEA04F(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xD1E1C64DF6DEA04F")]
#[doc(alias = "N_0xD1E1C64DF6DEA04F")]
#[inline]
pub fn _0xd1e1c64df6dea04f(p0: Entity, p1: i32, p2: bool) {
    invoke(0xD1E1C64DF6DEA04F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xD2089D29DD0ED348` — Native ID `0xD2089D29DD0ED348` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD2089D29DD0ED348`
/// - C++ signature: `Hash _0xD2089D29DD0ED348(Entity p0)`
#[doc(alias = "_0xD2089D29DD0ED348")]
#[doc(alias = "N_0xD2089D29DD0ED348")]
#[inline]
pub fn _0xd2089d29dd0ed348(p0: Entity) -> Hash {
    invoke(0xD2089D29DD0ED348, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD34A375954DCB0DA` — Native ID `0xD34A375954DCB0DA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD34A375954DCB0DA`
/// - C++ signature: `void _0xD34A375954DCB0DA(Entity p0, Hash p1, BOOL p2)`
#[doc(alias = "_0xD34A375954DCB0DA")]
#[doc(alias = "N_0xD34A375954DCB0DA")]
#[inline]
pub fn _0xd34a375954dcb0da(p0: Entity, p1: Hash, p2: bool) {
    invoke(0xD34A375954DCB0DA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xD3D194E53D8A2876` — Native ID `0xD3D194E53D8A2876` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD3D194E53D8A2876`
/// - C++ signature: `void _0xD3D194E53D8A2876(Entity p0)`
#[doc(alias = "_0xD3D194E53D8A2876")]
#[doc(alias = "N_0xD3D194E53D8A2876")]
#[inline]
pub fn _0xd3d194e53d8a2876(p0: Entity) {
    invoke(0xD3D194E53D8A2876, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD4284D0DB6C62766` — Native ID `0xD4284D0DB6C62766` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD4284D0DB6C62766`
/// - C++ signature: `void _0xD4284D0DB6C62766(Entity p0, int p1)`
#[doc(alias = "_0xD4284D0DB6C62766")]
#[doc(alias = "N_0xD4284D0DB6C62766")]
#[inline]
pub fn _0xd4284d0db6c62766(p0: Entity, p1: i32) {
    invoke(0xD4284D0DB6C62766, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xD5EB02416EA6AA82` — Native ID `0xD5EB02416EA6AA82` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD5EB02416EA6AA82`
/// - C++ signature: `void _0xD5EB02416EA6AA82(Entity p0, BOOL p1)`
#[doc(alias = "_0xD5EB02416EA6AA82")]
#[doc(alias = "N_0xD5EB02416EA6AA82")]
#[inline]
pub fn _0xd5eb02416ea6aa82(p0: Entity, p1: bool) {
    invoke(0xD5EB02416EA6AA82, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xD694CD2B5ED980B4` — Native ID `0xD694CD2B5ED980B4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD694CD2B5ED980B4`
/// - C++ signature: `int _0xD694CD2B5ED980B4(Entity p0)`
#[doc(alias = "_0xD694CD2B5ED980B4")]
#[doc(alias = "N_0xD694CD2B5ED980B4")]
#[inline]
pub fn _0xd694cd2b5ed980b4(p0: Entity) -> i32 {
    invoke(0xD694CD2B5ED980B4, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD7A983AE08CAD2D6` — Native ID `0xD7A983AE08CAD2D6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD7A983AE08CAD2D6`
/// - C++ signature: `Hash _0xD7A983AE08CAD2D6(Entity p0)`
#[doc(alias = "_0xD7A983AE08CAD2D6")]
#[doc(alias = "N_0xD7A983AE08CAD2D6")]
#[inline]
pub fn _0xd7a983ae08cad2d6(p0: Entity) -> Hash {
    invoke(0xD7A983AE08CAD2D6, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD90C8057DCE6B7D1` — Native ID `0xD90C8057DCE6B7D1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD90C8057DCE6B7D1`
/// - C++ signature: `BOOL _0xD90C8057DCE6B7D1(Entity p0)`
#[doc(alias = "_0xD90C8057DCE6B7D1")]
#[doc(alias = "N_0xD90C8057DCE6B7D1")]
#[inline]
pub fn _0xd90c8057dce6b7d1(p0: Entity) -> bool {
    invoke(0xD90C8057DCE6B7D1, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD97D0242193AB931` — Native ID `0xD97D0242193AB931` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD97D0242193AB931`
/// - C++ signature: `void _0xD97D0242193AB931(Entity p0, float p1, Hash p2)`
#[doc(alias = "_0xD97D0242193AB931")]
#[doc(alias = "N_0xD97D0242193AB931")]
#[inline]
pub fn _0xd97d0242193ab931(p0: Entity, p1: f32, p2: Hash) {
    invoke(0xD97D0242193AB931, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xD9AFB32292EBFD3B` — Native ID `0xD9AFB32292EBFD3B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD9AFB32292EBFD3B`
/// - C++ signature: `BOOL _0xD9AFB32292EBFD3B(Entity p0)`
#[doc(alias = "_0xD9AFB32292EBFD3B")]
#[doc(alias = "N_0xD9AFB32292EBFD3B")]
#[inline]
pub fn _0xd9afb32292ebfd3b(p0: Entity) -> bool {
    invoke(0xD9AFB32292EBFD3B, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xD9EA3C9383EA2D5F` — Native ID `0xD9EA3C9383EA2D5F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD9EA3C9383EA2D5F`
/// - C++ signature: `void _0xD9EA3C9383EA2D5F(Any p0)`
#[doc(alias = "_0xD9EA3C9383EA2D5F")]
#[doc(alias = "N_0xD9EA3C9383EA2D5F")]
#[inline]
pub fn _0xd9ea3c9383ea2d5f(p0: Any) {
    invoke(0xD9EA3C9383EA2D5F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xDA5A36CE85898F68` — Native ID `0xDA5A36CE85898F68` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDA5A36CE85898F68`
/// - C++ signature: `Any _0xDA5A36CE85898F68(Hash p0)`
#[doc(alias = "_0xDA5A36CE85898F68")]
#[doc(alias = "N_0xDA5A36CE85898F68")]
#[inline]
pub fn _0xda5a36ce85898f68(p0: Hash) -> Any {
    invoke(0xDA5A36CE85898F68, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xDB77266A4B13AB46` — Native ID `0xDB77266A4B13AB46` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDB77266A4B13AB46`
/// - C++ signature: `void _0xDB77266A4B13AB46(Entity p0, Hash p1)`
#[doc(alias = "_0xDB77266A4B13AB46")]
#[doc(alias = "N_0xDB77266A4B13AB46")]
#[inline]
pub fn _0xdb77266a4b13ab46(p0: Entity, p1: Hash) {
    invoke(0xDB77266A4B13AB46, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xDC00F71BFBAAAB90` — Native ID `0xDC00F71BFBAAAB90` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDC00F71BFBAAAB90`
/// - C++ signature: `BOOL _0xDC00F71BFBAAAB90(Entity p0)`
#[doc(alias = "_0xDC00F71BFBAAAB90")]
#[doc(alias = "N_0xDC00F71BFBAAAB90")]
#[inline]
pub fn _0xdc00f71bfbaaab90(p0: Entity) -> bool {
    invoke(0xDC00F71BFBAAAB90, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xDC5C6EEADB8B5D41` — Native ID `0xDC5C6EEADB8B5D41` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDC5C6EEADB8B5D41`
/// - C++ signature: `BOOL _0xDC5C6EEADB8B5D41(int p0)`
#[doc(alias = "_0xDC5C6EEADB8B5D41")]
#[doc(alias = "N_0xDC5C6EEADB8B5D41")]
#[inline]
pub fn _0xdc5c6eeadb8b5d41(p0: i32) -> bool {
    invoke(0xDC5C6EEADB8B5D41, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xDD4463DDB0170BA1` — Native ID `0xDD4463DDB0170BA1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDD4463DDB0170BA1`
/// - C++ signature: `BOOL _0xDD4463DDB0170BA1(Entity p0)`
#[doc(alias = "_0xDD4463DDB0170BA1")]
#[doc(alias = "N_0xDD4463DDB0170BA1")]
#[inline]
pub fn _0xdd4463ddb0170ba1(p0: Entity) -> bool {
    invoke(0xDD4463DDB0170BA1, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xDD8467BEF78551EA` — Native ID `0xDD8467BEF78551EA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDD8467BEF78551EA`
/// - C++ signature: `void _0xDD8467BEF78551EA(int p0, Hash p1)`
#[doc(alias = "_0xDD8467BEF78551EA")]
#[doc(alias = "N_0xDD8467BEF78551EA")]
#[inline]
pub fn _0xdd8467bef78551ea(p0: i32, p1: Hash) {
    invoke(0xDD8467BEF78551EA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xDECA532CA1D5FD7E` — Native ID `0xDECA532CA1D5FD7E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDECA532CA1D5FD7E`
/// - C++ signature: `void _0xDECA532CA1D5FD7E(int p0)`
#[doc(alias = "_0xDECA532CA1D5FD7E")]
#[doc(alias = "N_0xDECA532CA1D5FD7E")]
#[inline]
pub fn _0xdeca532ca1d5fd7e(p0: i32) {
    invoke(0xDECA532CA1D5FD7E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xE15FC0E50D632A34` — Native ID `0xE15FC0E50D632A34` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE15FC0E50D632A34`
/// - C++ signature: `void _0xE15FC0E50D632A34(Entity p0)`
#[doc(alias = "_0xE15FC0E50D632A34")]
#[doc(alias = "N_0xE15FC0E50D632A34")]
#[inline]
pub fn _0xe15fc0e50d632a34(p0: Entity) {
    invoke(0xE15FC0E50D632A34, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xE25769A7AD5DB275` — Native ID `0xE25769A7AD5DB275` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE25769A7AD5DB275`
/// - C++ signature: `void _0xE25769A7AD5DB275(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xE25769A7AD5DB275")]
#[doc(alias = "N_0xE25769A7AD5DB275")]
#[inline]
pub fn _0xe25769a7ad5db275(p0: Entity, p1: i32, p2: bool) {
    invoke(0xE25769A7AD5DB275, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xE635BEA1F614CD7F` — Native ID `0xE635BEA1F614CD7F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE635BEA1F614CD7F`
/// - C++ signature: `BOOL _0xE635BEA1F614CD7F(Entity p0)`
#[doc(alias = "_0xE635BEA1F614CD7F")]
#[doc(alias = "N_0xE635BEA1F614CD7F")]
#[inline]
pub fn _0xe635bea1f614cd7f(p0: Entity) -> bool {
    invoke(0xE635BEA1F614CD7F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xE8C86614412E22BD` — Native ID `0xE8C86614412E22BD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE8C86614412E22BD`
/// - C++ signature: `int _0xE8C86614412E22BD(Entity p0, int p1)`
#[doc(alias = "_0xE8C86614412E22BD")]
#[doc(alias = "N_0xE8C86614412E22BD")]
#[inline]
pub fn _0xe8c86614412e22bd(p0: Entity, p1: i32) -> i32 {
    invoke(0xE8C86614412E22BD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xE938BD84E5FBA373` — Native ID `0xE938BD84E5FBA373` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE938BD84E5FBA373`
/// - C++ signature: `void _0xE938BD84E5FBA373(Entity p0, int p1)`
#[doc(alias = "_0xE938BD84E5FBA373")]
#[doc(alias = "N_0xE938BD84E5FBA373")]
#[inline]
pub fn _0xe938bd84e5fba373(p0: Entity, p1: i32) {
    invoke(0xE938BD84E5FBA373, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xE949B37B74251850` — Native ID `0xE949B37B74251850` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE949B37B74251850`
/// - C++ signature: `void _0xE949B37B74251850(Entity p0, int p1)`
#[doc(alias = "_0xE949B37B74251850")]
#[doc(alias = "N_0xE949B37B74251850")]
#[inline]
pub fn _0xe949b37b74251850(p0: Entity, p1: i32) {
    invoke(0xE949B37B74251850, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xE9B709953296CC38` — Native ID `0xE9B709953296CC38` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE9B709953296CC38`
/// - C++ signature: `void _0xE9B709953296CC38(int p0, int p1)`
#[doc(alias = "_0xE9B709953296CC38")]
#[doc(alias = "N_0xE9B709953296CC38")]
#[inline]
pub fn _0xe9b709953296cc38(p0: i32, p1: i32) {
    invoke(0xE9B709953296CC38, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xE9FD50E9639E69CC` — Native ID `0xE9FD50E9639E69CC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE9FD50E9639E69CC`
/// - C++ signature: `float _0xE9FD50E9639E69CC(Entity p0)`
#[doc(alias = "_0xE9FD50E9639E69CC")]
#[doc(alias = "N_0xE9FD50E9639E69CC")]
#[inline]
pub fn _0xe9fd50e9639e69cc(p0: Entity) -> f32 {
    invoke(0xE9FD50E9639E69CC, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xEA1AD4B9D17F9CB9` — Native ID `0xEA1AD4B9D17F9CB9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA1AD4B9D17F9CB9`
/// - C++ signature: `BOOL _0xEA1AD4B9D17F9CB9(Entity p0)`
#[doc(alias = "_0xEA1AD4B9D17F9CB9")]
#[doc(alias = "N_0xEA1AD4B9D17F9CB9")]
#[inline]
pub fn _0xea1ad4b9d17f9cb9(p0: Entity) -> bool {
    invoke(0xEA1AD4B9D17F9CB9, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xEA1AD9F269938B4E` — Native ID `0xEA1AD9F269938B4E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA1AD9F269938B4E`
/// - C++ signature: `void _0xEA1AD9F269938B4E(Entity p0, BOOL p1)`
#[doc(alias = "_0xEA1AD9F269938B4E")]
#[doc(alias = "N_0xEA1AD9F269938B4E")]
#[inline]
pub fn _0xea1ad9f269938b4e(p0: Entity, p1: bool) {
    invoke(0xEA1AD9F269938B4E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xEA39920003C072AF` — Native ID `0xEA39920003C072AF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA39920003C072AF`
/// - C++ signature: `int _0xEA39920003C072AF(Entity p0, int p1)`
#[doc(alias = "_0xEA39920003C072AF")]
#[doc(alias = "N_0xEA39920003C072AF")]
#[inline]
pub fn _0xea39920003c072af(p0: Entity, p1: i32) -> i32 {
    invoke(0xEA39920003C072AF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xEA8C9C6AE5A5C392` — Native ID `0xEA8C9C6AE5A5C392` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA8C9C6AE5A5C392`
/// - C++ signature: `void _0xEA8C9C6AE5A5C392(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xEA8C9C6AE5A5C392")]
#[doc(alias = "N_0xEA8C9C6AE5A5C392")]
#[inline]
pub fn _0xea8c9c6ae5a5c392(p0: Entity, p1: i32, p2: bool) {
    invoke(0xEA8C9C6AE5A5C392, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xEAEE5B3A3646ABBF` — Native ID `0xEAEE5B3A3646ABBF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEAEE5B3A3646ABBF`
/// - C++ signature: `int _0xEAEE5B3A3646ABBF(int p0, int p1)`
#[doc(alias = "_0xEAEE5B3A3646ABBF")]
#[doc(alias = "N_0xEAEE5B3A3646ABBF")]
#[inline]
pub fn _0xeaee5b3a3646abbf(p0: i32, p1: i32) -> i32 {
    invoke(0xEAEE5B3A3646ABBF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xEBAC1F71D1A4A2E0` — Native ID `0xEBAC1F71D1A4A2E0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEBAC1F71D1A4A2E0`
/// - C++ signature: `void _0xEBAC1F71D1A4A2E0(Entity p0, int p1)`
#[doc(alias = "_0xEBAC1F71D1A4A2E0")]
#[doc(alias = "N_0xEBAC1F71D1A4A2E0")]
#[inline]
pub fn _0xebac1f71d1a4a2e0(p0: Entity, p1: i32) {
    invoke(0xEBAC1F71D1A4A2E0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xEBD9415696ACCF5C` — Native ID `0xEBD9415696ACCF5C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEBD9415696ACCF5C`
/// - C++ signature: `void _0xEBD9415696ACCF5C(Entity p0)`
#[doc(alias = "_0xEBD9415696ACCF5C")]
#[doc(alias = "N_0xEBD9415696ACCF5C")]
#[inline]
pub fn _0xebd9415696accf5c(p0: Entity) {
    invoke(0xEBD9415696ACCF5C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xEC17EE9CC45CD0F3` — Native ID `0xEC17EE9CC45CD0F3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEC17EE9CC45CD0F3`
/// - C++ signature: `BOOL _0xEC17EE9CC45CD0F3(Entity p0, Any p1, BOOL p2)`
#[doc(alias = "_0xEC17EE9CC45CD0F3")]
#[doc(alias = "N_0xEC17EE9CC45CD0F3")]
#[inline]
pub fn _0xec17ee9cc45cd0f3(p0: Entity, p1: Any, p2: bool) -> bool {
    invoke(0xEC17EE9CC45CD0F3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xEC62D94C3159124C` — Native ID `0xEC62D94C3159124C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEC62D94C3159124C`
/// - C++ signature: `BOOL _0xEC62D94C3159124C(Entity p0, Entity p1)`
#[doc(alias = "_0xEC62D94C3159124C")]
#[doc(alias = "N_0xEC62D94C3159124C")]
#[inline]
pub fn _0xec62d94c3159124c(p0: Entity, p1: Entity) -> bool {
    invoke(0xEC62D94C3159124C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xECDECAA4EBA97F19` — Native ID `0xECDECAA4EBA97F19` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xECDECAA4EBA97F19`
/// - C++ signature: `void _0xECDECAA4EBA97F19(Entity p0, BOOL p1, int p2)`
#[doc(alias = "_0xECDECAA4EBA97F19")]
#[doc(alias = "N_0xECDECAA4EBA97F19")]
#[inline]
pub fn _0xecdecaa4eba97f19(p0: Entity, p1: bool, p2: i32) {
    invoke(0xECDECAA4EBA97F19, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xEE6A12B8EBB94842` — Native ID `0xEE6A12B8EBB94842` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE6A12B8EBB94842`
/// - C++ signature: `void _0xEE6A12B8EBB94842(Entity p0, Hash p1)`
#[doc(alias = "_0xEE6A12B8EBB94842")]
#[doc(alias = "N_0xEE6A12B8EBB94842")]
#[inline]
pub fn _0xee6a12b8ebb94842(p0: Entity, p1: Hash) {
    invoke(0xEE6A12B8EBB94842, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xEF631C3EEEA7FB66` — Native ID `0xEF631C3EEEA7FB66` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF631C3EEEA7FB66`
/// - C++ signature: `Vector3 _0xEF631C3EEEA7FB66(Entity p0, float p1)`
#[doc(alias = "_0xEF631C3EEEA7FB66")]
#[doc(alias = "N_0xEF631C3EEEA7FB66")]
#[inline]
pub fn _0xef631c3eeea7fb66(p0: Entity, p1: f32) -> Vector3 {
    invoke(0xEF631C3EEEA7FB66, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xEFD72B9234D304F3` — Native ID `0xEFD72B9234D304F3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEFD72B9234D304F3`
/// - C++ signature: `void _0xEFD72B9234D304F3(Entity p0, int p1)`
#[doc(alias = "_0xEFD72B9234D304F3")]
#[doc(alias = "N_0xEFD72B9234D304F3")]
#[inline]
pub fn _0xefd72b9234d304f3(p0: Entity, p1: i32) {
    invoke(0xEFD72B9234D304F3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xF06F288995004337` — Native ID `0xF06F288995004337` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF06F288995004337`
/// - C++ signature: `void _0xF06F288995004337(Entity p0, BOOL p1)`
#[doc(alias = "_0xF06F288995004337")]
#[doc(alias = "N_0xF06F288995004337")]
#[inline]
pub fn _0xf06f288995004337(p0: Entity, p1: bool) {
    invoke(0xF06F288995004337, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xF0959BCF3DE80019` — Native ID `0xF0959BCF3DE80019` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF0959BCF3DE80019`
/// - C++ signature: `void _0xF0959BCF3DE80019(Any p0, Any p1)`
#[doc(alias = "_0xF0959BCF3DE80019")]
#[doc(alias = "N_0xF0959BCF3DE80019")]
#[inline]
pub fn _0xf0959bcf3de80019(p0: Any, p1: Any) {
    invoke(0xF0959BCF3DE80019, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xF2E666008D26ABD8` — Native ID `0xF2E666008D26ABD8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF2E666008D26ABD8`
/// - C++ signature: `void _0xF2E666008D26ABD8(Entity p0)`
#[doc(alias = "_0xF2E666008D26ABD8")]
#[doc(alias = "N_0xF2E666008D26ABD8")]
#[inline]
pub fn _0xf2e666008d26abd8(p0: Entity) {
    invoke(0xF2E666008D26ABD8, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xF3043095112DFF9F` — Native ID `0xF3043095112DFF9F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF3043095112DFF9F`
/// - C++ signature: `void _0xF3043095112DFF9F(Entity p0, Entity p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xF3043095112DFF9F")]
#[doc(alias = "N_0xF3043095112DFF9F")]
#[inline]
pub fn _0xf3043095112dff9f(p0: Entity, p1: Entity, p2: bool, p3: bool) {
    invoke(0xF3043095112DFF9F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_0xF377EDDFD1720842` — Native ID `0xF377EDDFD1720842` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF377EDDFD1720842`
/// - C++ signature: `float _0xF377EDDFD1720842(Entity p0, int p1)`
#[doc(alias = "_0xF377EDDFD1720842")]
#[doc(alias = "N_0xF377EDDFD1720842")]
#[inline]
pub fn _0xf377eddfd1720842(p0: Entity, p1: i32) -> f32 {
    invoke(0xF377EDDFD1720842, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xF390851D9963DA7B` — Native ID `0xF390851D9963DA7B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF390851D9963DA7B`
/// - C++ signature: `void _0xF390851D9963DA7B(Entity p0, Entity p1)`
#[doc(alias = "_0xF390851D9963DA7B")]
#[doc(alias = "N_0xF390851D9963DA7B")]
#[inline]
pub fn _0xf390851d9963da7b(p0: Entity, p1: Entity) {
    invoke(0xF390851D9963DA7B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xF70DA920004908BA` — Native ID `0xF70DA920004908BA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF70DA920004908BA`
/// - C++ signature: `Any _0xF70DA920004908BA(Entity p0)`
#[doc(alias = "_0xF70DA920004908BA")]
#[doc(alias = "N_0xF70DA920004908BA")]
#[inline]
pub fn _0xf70da920004908ba(p0: Entity) -> Any {
    invoke(0xF70DA920004908BA, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xF7502F4A60B3D0A0` — Native ID `0xF7502F4A60B3D0A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF7502F4A60B3D0A0`
/// - C++ signature: `void _0xF7502F4A60B3D0A0(int p0)`
#[doc(alias = "_0xF7502F4A60B3D0A0")]
#[doc(alias = "N_0xF7502F4A60B3D0A0")]
#[inline]
pub fn _0xf7502f4a60b3d0a0(p0: i32) {
    invoke(0xF7502F4A60B3D0A0, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xF83F8C7E731618B1` — Native ID `0xF83F8C7E731618B1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF83F8C7E731618B1`
/// - C++ signature: `void _0xF83F8C7E731618B1(Entity p0)`
#[doc(alias = "_0xF83F8C7E731618B1")]
#[doc(alias = "N_0xF83F8C7E731618B1")]
#[inline]
pub fn _0xf83f8c7e731618b1(p0: Entity) {
    invoke(0xF83F8C7E731618B1, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xF9FD66AF8509B6C3` — Native ID `0xF9FD66AF8509B6C3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF9FD66AF8509B6C3`
/// - C++ signature: `void _0xF9FD66AF8509B6C3(float p0)`
#[doc(alias = "_0xF9FD66AF8509B6C3")]
#[doc(alias = "N_0xF9FD66AF8509B6C3")]
#[inline]
pub fn _0xf9fd66af8509b6c3(p0: f32) {
    invoke(0xF9FD66AF8509B6C3, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xFA97E4101A5D2F1E` — Native ID `0xFA97E4101A5D2F1E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFA97E4101A5D2F1E`
/// - C++ signature: `BOOL _0xFA97E4101A5D2F1E(Entity p0, Entity p1)`
#[doc(alias = "_0xFA97E4101A5D2F1E")]
#[doc(alias = "N_0xFA97E4101A5D2F1E")]
#[inline]
pub fn _0xfa97e4101a5d2f1e(p0: Entity, p1: Entity) -> bool {
    invoke(0xFA97E4101A5D2F1E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xFACA287A3CDA126B` — Native ID `0xFACA287A3CDA126B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFACA287A3CDA126B`
/// - C++ signature: `void _0xFACA287A3CDA126B(Entity p0, int p1)`
#[doc(alias = "_0xFACA287A3CDA126B")]
#[doc(alias = "N_0xFACA287A3CDA126B")]
#[inline]
pub fn _0xfaca287a3cda126b(p0: Entity, p1: i32) {
    invoke(0xFACA287A3CDA126B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xFD2A24DE2B008690` — Native ID `0xFD2A24DE2B008690` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFD2A24DE2B008690`
/// - C++ signature: `BOOL _0xFD2A24DE2B008690(Entity p0)`
#[doc(alias = "_0xFD2A24DE2B008690")]
#[doc(alias = "N_0xFD2A24DE2B008690")]
#[inline]
pub fn _0xfd2a24de2b008690(p0: Entity) -> bool {
    invoke(0xFD2A24DE2B008690, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_0xFD9C071918446FC4` — Native ID `0xFD9C071918446FC4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFD9C071918446FC4`
/// - C++ signature: `void _0xFD9C071918446FC4(Entity p0, float p1)`
#[doc(alias = "_0xFD9C071918446FC4")]
#[doc(alias = "N_0xFD9C071918446FC4")]
#[inline]
pub fn _0xfd9c071918446fc4(p0: Entity, p1: f32) {
    invoke(0xFD9C071918446FC4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xFDAB495C21F6C315` — Native ID `0xFDAB495C21F6C315` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFDAB495C21F6C315`
/// - C++ signature: `BOOL _0xFDAB495C21F6C315(Entity p0, int p1, float p2)`
#[doc(alias = "_0xFDAB495C21F6C315")]
#[doc(alias = "N_0xFDAB495C21F6C315")]
#[inline]
pub fn _0xfdab495c21f6c315(p0: Entity, p1: i32, p2: f32) -> bool {
    invoke(0xFDAB495C21F6C315, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_0xFDF5C2281251A7EC` — Native ID `0xFDF5C2281251A7EC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFDF5C2281251A7EC`
/// - C++ signature: `void _0xFDF5C2281251A7EC(Entity p0, int p1)`
#[doc(alias = "_0xFDF5C2281251A7EC")]
#[doc(alias = "N_0xFDF5C2281251A7EC")]
#[inline]
pub fn _0xfdf5c2281251a7ec(p0: Entity, p1: i32) {
    invoke(0xFDF5C2281251A7EC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_0xFE4BBB412D32DD2E` — Native ID `0xFE4BBB412D32DD2E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFE4BBB412D32DD2E`
/// - C++ signature: `void _0xFE4BBB412D32DD2E()`
#[doc(alias = "_0xFE4BBB412D32DD2E")]
#[doc(alias = "N_0xFE4BBB412D32DD2E")]
#[inline]
pub fn _0xfe4bbb412d32dd2e() {
    invoke(0xFE4BBB412D32DD2E, |_| {})
}

/// `PED::_0xFEFB9B03C69ACE9A` — Native ID `0xFEFB9B03C69ACE9A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFEFB9B03C69ACE9A`
/// - C++ signature: `BOOL _0xFEFB9B03C69ACE9A(Entity p0)`
#[doc(alias = "_0xFEFB9B03C69ACE9A")]
#[doc(alias = "N_0xFEFB9B03C69ACE9A")]
#[inline]
pub fn _0xfefb9b03c69ace9a(p0: Entity) -> bool {
    invoke(0xFEFB9B03C69ACE9A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_ADD_PED_STAY_OUT_VOLUME` — Native ID `0x84CC840F164E97AD` (`guide`).
///
/// - FiveM Lua alias: `_AddPedStayOutVolume`
/// - C++ signature: `int _ADD_PED_STAY_OUT_VOLUME(Entity p0, int p1)`
#[doc(alias = "_ADD_PED_STAY_OUT_VOLUME")]
#[doc(alias = "_AddPedStayOutVolume")]
#[inline]
pub fn _add_ped_stay_out_volume(p0: Entity, p1: i32) -> i32 {
    invoke(0x84CC840F164E97AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_ADD_SCENARIO_BLOCKING_VOLUME` — Native ID `0x1A24ECD6B3C636A5` (`guide`).
///
/// - FiveM Lua alias: `_AddScenarioBlockingVolume`
/// - C++ signature: `int _ADD_SCENARIO_BLOCKING_VOLUME(int p0, BOOL p1, int p2)`
#[doc(alias = "_ADD_SCENARIO_BLOCKING_VOLUME")]
#[doc(alias = "_AddScenarioBlockingVolume")]
#[inline]
pub fn _add_scenario_blocking_volume(p0: i32, p1: bool, p2: i32) -> i32 {
    invoke(0x1A24ECD6B3C636A5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_ARE_ALL_AMBIENT_PED_RESERVATIONS_READY` — Native ID `0x6C11AB8DA1BDF00D` (`guide`).
///
/// - FiveM Lua alias: `_AreAllAmbientPedReservationsReady`
/// - C++ signature: `BOOL _ARE_ALL_AMBIENT_PED_RESERVATIONS_READY()`
#[doc(alias = "_ARE_ALL_AMBIENT_PED_RESERVATIONS_READY")]
#[doc(alias = "_AreAllAmbientPedReservationsReady")]
#[inline]
pub fn _are_all_ambient_ped_reservations_ready() -> bool {
    invoke(0x6C11AB8DA1BDF00D, |_| {})
}

/// `PED::_ATTACH_VOLUME_TO_ENTITY` — Native ID `0x7587D23F83FF303B` (`guide`).
///
/// - FiveM Lua alias: `_AttachVolumeToEntity`
/// - C++ signature: `void _ATTACH_VOLUME_TO_ENTITY(int p0, Entity p1, Vector3 p2, Vector3 p3, int p4, BOOL p5)`
#[doc(alias = "_ATTACH_VOLUME_TO_ENTITY")]
#[doc(alias = "_AttachVolumeToEntity")]
#[inline]
pub fn _attach_volume_to_entity(p0: i32, p1: Entity, p2: Vector3, p3: Vector3, p4: i32, p5: bool) {
    invoke(0x7587D23F83FF303B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PED::_CAN_PED_HEAR_TARGET_PED` — Native ID `0x5C4FE9FEF1561534` (`guide`).
///
/// - FiveM Lua alias: `_CanPedHearTargetPed`
/// - C++ signature: `BOOL _CAN_PED_HEAR_TARGET_PED(Entity p0, Entity p1)`
#[doc(alias = "_CAN_PED_HEAR_TARGET_PED")]
#[doc(alias = "_CanPedHearTargetPed")]
#[inline]
pub fn _can_ped_hear_target_ped(p0: Entity, p1: Entity) -> bool {
    invoke(0x5C4FE9FEF1561534, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_CHANGE_PED_STAMINA` — Native ID `0x3F1794613C2B48AB` (`guide`).
///
/// - FiveM Lua alias: `_ChangePedStamina`
/// - C++ signature: `BOOL _CHANGE_PED_STAMINA(Entity p0, float p1)`
#[doc(alias = "_CHANGE_PED_STAMINA")]
#[doc(alias = "_ChangePedStamina")]
#[inline]
pub fn _change_ped_stamina(p0: Entity, p1: f32) -> bool {
    invoke(0x3F1794613C2B48AB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_CLEAR_PED_COMBAT_STYLE` — Native ID `0xD7CD496F877EA03A` (`guide`).
///
/// - FiveM Lua alias: `_ClearPedCombatStyle`
/// - C++ signature: `void _CLEAR_PED_COMBAT_STYLE(Entity p0, int p1)`
#[doc(alias = "_CLEAR_PED_COMBAT_STYLE")]
#[doc(alias = "_ClearPedCombatStyle")]
#[inline]
pub fn _clear_ped_combat_style(p0: Entity, p1: i32) {
    invoke(0xD7CD496F877EA03A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_CLEAR_PED_COMBAT_STYLE_MOD` — Native ID `0x32834DC6E05ECD34` (`guide`).
///
/// - FiveM Lua alias: `_ClearPedCombatStyleMod`
/// - C++ signature: `void _CLEAR_PED_COMBAT_STYLE_MOD(Entity p0, Hash p1)`
#[doc(alias = "_CLEAR_PED_COMBAT_STYLE_MOD")]
#[doc(alias = "_ClearPedCombatStyleMod")]
#[inline]
pub fn _clear_ped_combat_style_mod(p0: Entity, p1: Hash) {
    invoke(0x32834DC6E05ECD34, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_CLEAR_PED_DESIRED_LOCO_MOTION_TYPE` — Native ID `0x2705DD77A70824A4` (`guide`).
///
/// - FiveM Lua alias: `_ClearPedDesiredLocoMotionType`
/// - C++ signature: `void _CLEAR_PED_DESIRED_LOCO_MOTION_TYPE(Entity p0)`
#[doc(alias = "_CLEAR_PED_DESIRED_LOCO_MOTION_TYPE")]
#[doc(alias = "_ClearPedDesiredLocoMotionType")]
#[inline]
pub fn _clear_ped_desired_loco_motion_type(p0: Entity) {
    invoke(0x2705DD77A70824A4, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_COMPUTE_PED_MOVE_BLEND_RATIO_FOR_MAX_SPEED` — Native ID `0xF9862919B940D57E` (`guide`).
///
/// - FiveM Lua alias: `_ComputePedMoveBlendRatioForMaxSpeed`
/// - C++ signature: `float _COMPUTE_PED_MOVE_BLEND_RATIO_FOR_MAX_SPEED(Entity p0, float p1)`
#[doc(alias = "_COMPUTE_PED_MOVE_BLEND_RATIO_FOR_MAX_SPEED")]
#[doc(alias = "_ComputePedMoveBlendRatioForMaxSpeed")]
#[inline]
pub fn _compute_ped_move_blend_ratio_for_max_speed(p0: Entity, p1: f32) -> f32 {
    invoke(0xF9862919B940D57E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_DETACH_VOLUME_FROM_ENTITY` — Native ID `0xE41AC3D7E6368A47` (`guide`).
///
/// - FiveM Lua alias: `_DetachVolumeFromEntity`
/// - C++ signature: `void _DETACH_VOLUME_FROM_ENTITY(int p0, Entity p1)`
#[doc(alias = "_DETACH_VOLUME_FROM_ENTITY")]
#[doc(alias = "_DetachVolumeFromEntity")]
#[inline]
pub fn _detach_volume_from_entity(p0: i32, p1: Entity) {
    invoke(0xE41AC3D7E6368A47, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_FAKE_SET_PED_LOCO_INJURED` — Native ID `0xA7167B7E74C34F7E` (`guide`).
///
/// - FiveM Lua alias: `_FakeSetPedLocoInjured`
/// - C++ signature: `void _FAKE_SET_PED_LOCO_INJURED(Entity p0, BOOL p1, float p2)`
#[doc(alias = "_FAKE_SET_PED_LOCO_INJURED")]
#[doc(alias = "_FakeSetPedLocoInjured")]
#[inline]
pub fn _fake_set_ped_loco_injured(p0: Entity, p1: bool, p2: f32) {
    invoke(0xA7167B7E74C34F7E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_FORCE_PED_DEATH` — Native ID `0xA2BACC75E3178AAF` (`guide`).
///
/// - FiveM Lua alias: `_ForcePedDeath`
/// - C++ signature: `void _FORCE_PED_DEATH(Entity p0, Entity p1, Hash p2)`
#[doc(alias = "_FORCE_PED_DEATH")]
#[doc(alias = "_ForcePedDeath")]
#[inline]
pub fn _force_ped_death(p0: Entity, p1: Entity, p2: Hash) {
    invoke(0xA2BACC75E3178AAF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_GET_ACCURACY_AGAINST_LOCAL_PLAYER_MODIFIER` — Native ID `0xA68945DD236D8C26` (`guide`).
///
/// - FiveM Lua alias: `_GetAccuracyAgainstLocalPlayerModifier`
/// - C++ signature: `float _GET_ACCURACY_AGAINST_LOCAL_PLAYER_MODIFIER(Entity p0)`
#[doc(alias = "_GET_ACCURACY_AGAINST_LOCAL_PLAYER_MODIFIER")]
#[doc(alias = "_GetAccuracyAgainstLocalPlayerModifier")]
#[inline]
pub fn _get_accuracy_against_local_player_modifier(p0: Entity) -> f32 {
    invoke(0xA68945DD236D8C26, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_BLOCKING_OF_NON_TEMPORARY_EVENTS` — Native ID `0x0FCD5772D974C514` (`guide`).
///
/// - FiveM Lua alias: `_GetBlockingOfNonTemporaryEvents`
/// - C++ signature: `BOOL _GET_BLOCKING_OF_NON_TEMPORARY_EVENTS(Entity p0)`
#[doc(alias = "_GET_BLOCKING_OF_NON_TEMPORARY_EVENTS")]
#[doc(alias = "_GetBlockingOfNonTemporaryEvents")]
#[inline]
pub fn _get_blocking_of_non_temporary_events(p0: Entity) -> bool {
    invoke(0x0FCD5772D974C514, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_CARRIER_AS_HUMAN` — Native ID `0x3720BA1186BBC2A9` (`guide`).
///
/// - FiveM Lua alias: `_GetCarrierAsHuman`
/// - C++ signature: `Entity _GET_CARRIER_AS_HUMAN(Entity p0)`
#[doc(alias = "_GET_CARRIER_AS_HUMAN")]
#[doc(alias = "_GetCarrierAsHuman")]
#[inline]
pub fn _get_carrier_as_human(p0: Entity) -> Entity {
    invoke(0x3720BA1186BBC2A9, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_CARRIER_AS_PED` — Native ID `0x21FFB32BF647C197` (`guide`).
///
/// - FiveM Lua alias: `_GetCarrierAsPed`
/// - C++ signature: `Entity _GET_CARRIER_AS_PED(Entity p0)`
#[doc(alias = "_GET_CARRIER_AS_PED")]
#[doc(alias = "_GetCarrierAsPed")]
#[inline]
pub fn _get_carrier_as_ped(p0: Entity) -> Entity {
    invoke(0x21FFB32BF647C197, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_FIRST_ENTITY_PED_IS_CARRYING` — Native ID `0xB0D3D66927F932D5` (`guide`).
///
/// - FiveM Lua alias: `_GetFirstEntityPedIsCarrying`
/// - C++ signature: `Entity _GET_FIRST_ENTITY_PED_IS_CARRYING(Entity p0)`
#[doc(alias = "_GET_FIRST_ENTITY_PED_IS_CARRYING")]
#[doc(alias = "_GetFirstEntityPedIsCarrying")]
#[inline]
pub fn _get_first_entity_ped_is_carrying(p0: Entity) -> Entity {
    invoke(0xB0D3D66927F932D5, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_GROUP_FORMATION` — Native ID `0xFF836F94EC5E4F9E` (`guide`).
///
/// - FiveM Lua alias: `_GetGroupFormation`
/// - C++ signature: `int _GET_GROUP_FORMATION(Entity p0)`
#[doc(alias = "_GET_GROUP_FORMATION")]
#[doc(alias = "_GetGroupFormation")]
#[inline]
pub fn _get_group_formation(p0: Entity) -> i32 {
    invoke(0xFF836F94EC5E4F9E, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_IS_PED_IN_DISPUTE_WITH_PED` — Native ID `0xEDFEB46DCCEAAF4D` (`guide`).
///
/// - FiveM Lua alias: `_GetIsPedInDisputeWithPed`
/// - C++ signature: `BOOL _GET_IS_PED_IN_DISPUTE_WITH_PED(Entity p0, Entity p1)`
#[doc(alias = "_GET_IS_PED_IN_DISPUTE_WITH_PED")]
#[doc(alias = "_GetIsPedInDisputeWithPed")]
#[inline]
pub fn _get_is_ped_in_dispute_with_ped(p0: Entity, p1: Entity) -> bool {
    invoke(0xEDFEB46DCCEAAF4D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_GET_NUM_FREE_SLOTS_IN_PED_POOL` — Native ID `0x356EA71DCEC88712` (`verified-high`).
///
/// - FiveM Lua alias: `_GetNumFreeSlotsInPedPool`
/// - C++ signature: `Hash _GET_NUM_FREE_SLOTS_IN_PED_POOL()`
#[doc(alias = "_GET_NUM_FREE_SLOTS_IN_PED_POOL")]
#[doc(alias = "_GetNumFreeSlotsInPedPool")]
#[inline]
pub fn _get_num_free_slots_in_ped_pool() -> Hash {
    invoke(0x356EA71DCEC88712, |_| {})
}

/// `PED::_GET_NUM_RESERVED_AMBIENT_PEDS_DESIRED` — Native ID `0x9E355B979D21B90F` (`guide`).
///
/// - FiveM Lua alias: `_GetNumReservedAmbientPedsDesired`
/// - C++ signature: `Hash _GET_NUM_RESERVED_AMBIENT_PEDS_DESIRED()`
#[doc(alias = "_GET_NUM_RESERVED_AMBIENT_PEDS_DESIRED")]
#[doc(alias = "_GetNumReservedAmbientPedsDesired")]
#[inline]
pub fn _get_num_reserved_ambient_peds_desired() -> Hash {
    invoke(0x9E355B979D21B90F, |_| {})
}

/// `PED::_GET_NUM_RESERVED_AMBIENT_PEDS_READY` — Native ID `0x887E6440A3E97AAD` (`guide`).
///
/// - FiveM Lua alias: `_GetNumReservedAmbientPedsReady`
/// - C++ signature: `Hash _GET_NUM_RESERVED_AMBIENT_PEDS_READY()`
#[doc(alias = "_GET_NUM_RESERVED_AMBIENT_PEDS_READY")]
#[doc(alias = "_GetNumReservedAmbientPedsReady")]
#[inline]
pub fn _get_num_reserved_ambient_peds_ready() -> Hash {
    invoke(0x887E6440A3E97AAD, |_| {})
}

/// `PED::_GET_PED_BLACKBOARD_BOOL` — Native ID `0x67D296BAB670D188` (`guide`).
///
/// - FiveM Lua alias: `_GetPedBlackboardBool`
/// - C++ signature: `BOOL _GET_PED_BLACKBOARD_BOOL(Entity p0, int p1)`
#[doc(alias = "_GET_PED_BLACKBOARD_BOOL")]
#[doc(alias = "_GetPedBlackboardBool")]
#[inline]
pub fn _get_ped_blackboard_bool(p0: Entity, p1: i32) -> bool {
    invoke(0x67D296BAB670D188, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_GET_PED_BLACKBOARD_FLOAT` — Native ID `0xEE704BA1A91A72B2` (`guide`).
///
/// - FiveM Lua alias: `_GetPedBlackboardFloat`
/// - C++ signature: `float _GET_PED_BLACKBOARD_FLOAT(Entity p0, int p1)`
#[doc(alias = "_GET_PED_BLACKBOARD_FLOAT")]
#[doc(alias = "_GetPedBlackboardFloat")]
#[inline]
pub fn _get_ped_blackboard_float(p0: Entity, p1: i32) -> f32 {
    invoke(0xEE704BA1A91A72B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_GET_PED_BLACKBOARD_HASH` — Native ID `0x4406F5C340A186E4` (`guide`).
///
/// - FiveM Lua alias: `_GetPedBlackboardHash`
/// - C++ signature: `Hash _GET_PED_BLACKBOARD_HASH(Entity p0, int p1)`
#[doc(alias = "_GET_PED_BLACKBOARD_HASH")]
#[doc(alias = "_GetPedBlackboardHash")]
#[inline]
pub fn _get_ped_blackboard_hash(p0: Entity, p1: i32) -> Hash {
    invoke(0x4406F5C340A186E4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_GET_PED_BRAWLING_STYLE` — Native ID `0xBBA013AE1394A641` (`guide`).
///
/// - FiveM Lua alias: `_GetPedBrawlingStyle`
/// - C++ signature: `Hash _GET_PED_BRAWLING_STYLE(Entity p0)`
#[doc(alias = "_GET_PED_BRAWLING_STYLE")]
#[doc(alias = "_GetPedBrawlingStyle")]
#[inline]
pub fn _get_ped_brawling_style(p0: Entity) -> Hash {
    invoke(0xBBA013AE1394A641, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_COMBAT_ATTRIBUTE` — Native ID `0x91D61B1C33D4DFA6` (`guide`).
///
/// - FiveM Lua alias: `_GetPedCombatAttribute`
/// - C++ signature: `BOOL _GET_PED_COMBAT_ATTRIBUTE(Entity p0, int p1)`
#[doc(alias = "_GET_PED_COMBAT_ATTRIBUTE")]
#[doc(alias = "_GetPedCombatAttribute")]
#[inline]
pub fn _get_ped_combat_attribute(p0: Entity, p1: i32) -> bool {
    invoke(0x91D61B1C33D4DFA6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_GET_PED_DAMAGE_CLEANLINESS` — Native ID `0x0174F4B57710012A` (`guide`).
///
/// - FiveM Lua alias: `_GetPedDamageCleanliness`
/// - C++ signature: `int _GET_PED_DAMAGE_CLEANLINESS(Entity p0)`
#[doc(alias = "_GET_PED_DAMAGE_CLEANLINESS")]
#[doc(alias = "_GetPedDamageCleanliness")]
#[inline]
pub fn _get_ped_damage_cleanliness(p0: Entity) -> i32 {
    invoke(0x0174F4B57710012A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_DEFENSIVE_VOLUME` — Native ID `0xF87CC96410D19078` (`guide`).
///
/// - FiveM Lua alias: `_GetPedDefensiveVolume`
/// - C++ signature: `int _GET_PED_DEFENSIVE_VOLUME(Entity p0, BOOL p1)`
#[doc(alias = "_GET_PED_DEFENSIVE_VOLUME")]
#[doc(alias = "_GetPedDefensiveVolume")]
#[inline]
pub fn _get_ped_defensive_volume(p0: Entity, p1: bool) -> i32 {
    invoke(0xF87CC96410D19078, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_GET_PED_DRUNKNESS` — Native ID `0xB965429790489BBD` (`guide`).
///
/// - FiveM Lua alias: `_GetPedDrunkness`
/// - C++ signature: `float _GET_PED_DRUNKNESS(Entity p0)`
#[doc(alias = "_GET_PED_DRUNKNESS")]
#[doc(alias = "_GetPedDrunkness")]
#[inline]
pub fn _get_ped_drunkness(p0: Entity) -> f32 {
    invoke(0xB965429790489BBD, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_GRAPPLER` — Native ID `0x9DD62CE82F48514A` (`guide`).
///
/// - FiveM Lua alias: `_GetPedGrappler`
/// - C++ signature: `Entity _GET_PED_GRAPPLER(Entity p0)`
#[doc(alias = "_GET_PED_GRAPPLER")]
#[doc(alias = "_GetPedGrappler")]
#[inline]
pub fn _get_ped_grappler(p0: Entity) -> Entity {
    invoke(0x9DD62CE82F48514A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_GRAPPLE_STYLE` — Native ID `0xF0290C1C8AC4EA52` (`guide`).
///
/// - FiveM Lua alias: `_GetPedGrappleStyle`
/// - C++ signature: `Hash _GET_PED_GRAPPLE_STYLE(Entity p0)`
#[doc(alias = "_GET_PED_GRAPPLE_STYLE")]
#[doc(alias = "_GetPedGrappleStyle")]
#[inline]
pub fn _get_ped_grapple_style(p0: Entity) -> Hash {
    invoke(0xF0290C1C8AC4EA52, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_HAS_INTERACTED_WITH_PLAYER` — Native ID `0xBB4954CB6B81BC0A` (`guide`).
///
/// - FiveM Lua alias: `_GetPedHasInteractedWithPlayer`
/// - C++ signature: `BOOL _GET_PED_HAS_INTERACTED_WITH_PLAYER(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "_GET_PED_HAS_INTERACTED_WITH_PLAYER")]
#[doc(alias = "_GetPedHasInteractedWithPlayer")]
#[inline]
pub fn _get_ped_has_interacted_with_player(p0: Entity, p1: i32, p2: i32, p3: i32) -> bool {
    invoke(0xBB4954CB6B81BC0A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_GET_PED_HAS_SIMPLE_PLAYER_MEMORY_CHANGED` — Native ID `0x90E268493C66A2C6` (`guide`).
///
/// - FiveM Lua alias: `_GetPedHasSimplePlayerMemoryChanged`
/// - C++ signature: `BOOL _GET_PED_HAS_SIMPLE_PLAYER_MEMORY_CHANGED(Entity p0, int p1, int p2)`
#[doc(alias = "_GET_PED_HAS_SIMPLE_PLAYER_MEMORY_CHANGED")]
#[doc(alias = "_GetPedHasSimplePlayerMemoryChanged")]
#[inline]
pub fn _get_ped_has_simple_player_memory_changed(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x90E268493C66A2C6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_GET_PED_HEIGHT` — Native ID `0x8DEE048BE2B6E330` (`guide`).
///
/// - FiveM Lua alias: `_GetPedHeight`
/// - C++ signature: `float _GET_PED_HEIGHT(Entity p0)`
#[doc(alias = "_GET_PED_HEIGHT")]
#[doc(alias = "_GetPedHeight")]
#[inline]
pub fn _get_ped_height(p0: Entity) -> f32 {
    invoke(0x8DEE048BE2B6E330, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_INTERACTION_PERSONALITY` — Native ID `0x4507736D2852C381` (`guide`).
///
/// - FiveM Lua alias: `_GetPedInteractionPersonality`
/// - C++ signature: `Hash _GET_PED_INTERACTION_PERSONALITY(Entity p0)`
#[doc(alias = "_GET_PED_INTERACTION_PERSONALITY")]
#[doc(alias = "_GetPedInteractionPersonality")]
#[inline]
pub fn _get_ped_interaction_personality(p0: Entity) -> Hash {
    invoke(0x4507736D2852C381, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_LAST_DROPPED_HAT` — Native ID `0x625203BDE08EB185` (`guide`).
///
/// - FiveM Lua alias: `_GetPedLastDroppedHat`
/// - C++ signature: `Entity _GET_PED_LAST_DROPPED_HAT(Entity p0)`
#[doc(alias = "_GET_PED_LAST_DROPPED_HAT")]
#[doc(alias = "_GetPedLastDroppedHat")]
#[inline]
pub fn _get_ped_last_dropped_hat(p0: Entity) -> Entity {
    invoke(0x625203BDE08EB185, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_MAX_STAMINA` — Native ID `0x49EC11AA34BD501D` (`guide`).
///
/// - FiveM Lua alias: `_GetPedMaxStamina`
/// - C++ signature: `float _GET_PED_MAX_STAMINA(Entity p0)`
#[doc(alias = "_GET_PED_MAX_STAMINA")]
#[doc(alias = "_GetPedMaxStamina")]
#[inline]
pub fn _get_ped_max_stamina(p0: Entity) -> f32 {
    invoke(0x49EC11AA34BD501D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_REGISTER_PROP` — Native ID `0x743FFF14B2F2D1C2` (`guide`).
///
/// - FiveM Lua alias: `_GetPedRegisterProp`
/// - C++ signature: `Entity _GET_PED_REGISTER_PROP(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_GET_PED_REGISTER_PROP")]
#[doc(alias = "_GetPedRegisterProp")]
#[inline]
pub fn _get_ped_register_prop(p0: Entity, p1: i32, p2: bool) -> Entity {
    invoke(0x743FFF14B2F2D1C2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_GET_PED_SEEING_RANGE` — Native ID `0x9D606DF3D4562840` (`guide`).
///
/// - FiveM Lua alias: `_GetPedSeeingRange`
/// - C++ signature: `float _GET_PED_SEEING_RANGE(Entity p0)`
#[doc(alias = "_GET_PED_SEEING_RANGE")]
#[doc(alias = "_GetPedSeeingRange")]
#[inline]
pub fn _get_ped_seeing_range(p0: Entity) -> f32 {
    invoke(0x9D606DF3D4562840, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_PED_STAMINA` — Native ID `0x76C5574A88A5E358` (`guide`).
///
/// - FiveM Lua alias: `_GetPedStamina`
/// - C++ signature: `float _GET_PED_STAMINA(Entity p0)`
#[doc(alias = "_GET_PED_STAMINA")]
#[doc(alias = "_GetPedStamina")]
#[inline]
pub fn _get_ped_stamina(p0: Entity) -> f32 {
    invoke(0x76C5574A88A5E358, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_STAMINA_DEPLETION_MULTIPLIER` — Native ID `0xA65F76A47DA0922A` (`guide`).
///
/// - FiveM Lua alias: `_GetStaminaDepletionMultiplier`
/// - C++ signature: `float _GET_STAMINA_DEPLETION_MULTIPLIER(Entity p0)`
#[doc(alias = "_GET_STAMINA_DEPLETION_MULTIPLIER")]
#[doc(alias = "_GetStaminaDepletionMultiplier")]
#[inline]
pub fn _get_stamina_depletion_multiplier(p0: Entity) -> f32 {
    invoke(0xA65F76A47DA0922A, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_STAMINA_RECHARGE_MULTIPLIER` — Native ID `0x09CB540F1897814D` (`guide`).
///
/// - FiveM Lua alias: `_GetStaminaRechargeMultiplier`
/// - C++ signature: `float _GET_STAMINA_RECHARGE_MULTIPLIER(Entity p0)`
#[doc(alias = "_GET_STAMINA_RECHARGE_MULTIPLIER")]
#[doc(alias = "_GetStaminaRechargeMultiplier")]
#[inline]
pub fn _get_stamina_recharge_multiplier(p0: Entity) -> f32 {
    invoke(0x09CB540F1897814D, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_GET_TOTAL_PED_DAMAGE_FROM_AI` — Native ID `0xD60941296D371535` (`guide`).
///
/// - FiveM Lua alias: `_GetTotalPedDamageFromAi`
/// - C++ signature: `float _GET_TOTAL_PED_DAMAGE_FROM_AI(Entity p0)`
#[doc(alias = "_GET_TOTAL_PED_DAMAGE_FROM_AI")]
#[doc(alias = "_GetTotalPedDamageFromAi")]
#[inline]
pub fn _get_total_ped_damage_from_ai(p0: Entity) -> f32 {
    invoke(0xD60941296D371535, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_HAS_PED_BEEN_SHOVED_RECENTLY` — Native ID `0x9EC01035D60317DA` (`guide`).
///
/// - FiveM Lua alias: `_HasPedBeenShovedRecently`
/// - C++ signature: `BOOL _HAS_PED_BEEN_SHOVED_RECENTLY(Entity p0, int p1)`
#[doc(alias = "_HAS_PED_BEEN_SHOVED_RECENTLY")]
#[doc(alias = "_HasPedBeenShovedRecently")]
#[inline]
pub fn _has_ped_been_shoved_recently(p0: Entity, p1: i32) -> bool {
    invoke(0x9EC01035D60317DA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_HAS_PED_EMOTIONAL_PRESET_LOADED` — Native ID `0xD96A260621C6FB4D` (`guide`).
///
/// - FiveM Lua alias: `_HasPedEmotionalPresetLoaded`
/// - C++ signature: `BOOL _HAS_PED_EMOTIONAL_PRESET_LOADED(Entity p0, int p1)`
#[doc(alias = "_HAS_PED_EMOTIONAL_PRESET_LOADED")]
#[doc(alias = "_HasPedEmotionalPresetLoaded")]
#[inline]
pub fn _has_ped_emotional_preset_loaded(p0: Entity, p1: i32) -> bool {
    invoke(0xD96A260621C6FB4D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_HAS_PED_SHOT_RECENTLY` — Native ID `0x94781DCF48244D67` (`guide`).
///
/// - FiveM Lua alias: `_HasPedShotRecently`
/// - C++ signature: `BOOL _HAS_PED_SHOT_RECENTLY(Entity p0, float p1)`
#[doc(alias = "_HAS_PED_SHOT_RECENTLY")]
#[doc(alias = "_HasPedShotRecently")]
#[inline]
pub fn _has_ped_shot_recently(p0: Entity, p1: f32) -> bool {
    invoke(0x94781DCF48244D67, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_IS_ANIMAL_SKINNED` — Native ID `0xE63EAC6E775AA9B4` (`guide`).
///
/// - FiveM Lua alias: `_IsAnimalSkinned`
/// - C++ signature: `BOOL _IS_ANIMAL_SKINNED(Entity p0)`
#[doc(alias = "_IS_ANIMAL_SKINNED")]
#[doc(alias = "_IsAnimalSkinned")]
#[inline]
pub fn _is_animal_skinned(p0: Entity) -> bool {
    invoke(0xE63EAC6E775AA9B4, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_IS_PED_CLIMBING_LADDER` — Native ID `0x4972AD4AA69BCBDB` (`guide`).
///
/// - FiveM Lua alias: `_IsPedClimbingLadder`
/// - C++ signature: `BOOL _IS_PED_CLIMBING_LADDER(Entity p0)`
#[doc(alias = "_IS_PED_CLIMBING_LADDER")]
#[doc(alias = "_IsPedClimbingLadder")]
#[inline]
pub fn _is_ped_climbing_ladder(p0: Entity) -> bool {
    invoke(0x4972AD4AA69BCBDB, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_IS_PED_COWERING` — Native ID `0x0A8FE2EB4F79373F` (`guide`).
///
/// - FiveM Lua alias: `_IsPedCowering`
/// - C++ signature: `int _IS_PED_COWERING(Entity p0)`
#[doc(alias = "_IS_PED_COWERING")]
#[doc(alias = "_IsPedCowering")]
#[inline]
pub fn _is_ped_cowering(p0: Entity) -> i32 {
    invoke(0x0A8FE2EB4F79373F, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_IS_PED_DRUNK` — Native ID `0x10E774DDAF0EDB19` (`guide`).
///
/// - FiveM Lua alias: `_IsPedDrunk`
/// - C++ signature: `BOOL _IS_PED_DRUNK(Entity p0)`
#[doc(alias = "_IS_PED_DRUNK")]
#[doc(alias = "_IsPedDrunk")]
#[inline]
pub fn _is_ped_drunk(p0: Entity) -> bool {
    invoke(0x10E774DDAF0EDB19, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_IS_PED_INTIMIDATED` — Native ID `0x47C1D415A88864AA` (`guide`).
///
/// - FiveM Lua alias: `_IsPedIntimidated`
/// - C++ signature: `BOOL _IS_PED_INTIMIDATED(Entity p0)`
#[doc(alias = "_IS_PED_INTIMIDATED")]
#[doc(alias = "_IsPedIntimidated")]
#[inline]
pub fn _is_ped_intimidated(p0: Entity) -> bool {
    invoke(0x47C1D415A88864AA, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_IS_PED_IN_NAVIGABLE_WATER` — Native ID `0xE6F8F3C623772F98` (`guide`).
///
/// - FiveM Lua alias: `_IsPedInNavigableWater`
/// - C++ signature: `BOOL _IS_PED_IN_NAVIGABLE_WATER(Entity p0)`
#[doc(alias = "_IS_PED_IN_NAVIGABLE_WATER")]
#[doc(alias = "_IsPedInNavigableWater")]
#[inline]
pub fn _is_ped_in_navigable_water(p0: Entity) -> bool {
    invoke(0xE6F8F3C623772F98, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_IS_PED_IN_POINT` — Native ID `0xAF04EE80F87F8954` (`guide`).
///
/// - FiveM Lua alias: `_IsPedInPoint`
/// - C++ signature: `BOOL _IS_PED_IN_POINT(Entity p0, Vector3 p1, float p2, BOOL p3)`
#[doc(alias = "_IS_PED_IN_POINT")]
#[doc(alias = "_IsPedInPoint")]
#[inline]
pub fn _is_ped_in_point(p0: Entity, p1: Vector3, p2: f32, p3: bool) -> bool {
    invoke(0xAF04EE80F87F8954, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_IS_PED_LEADING_ANY_GROUP` — Native ID `0x185F1F0E6E889F30` (`guide`).
///
/// - FiveM Lua alias: `_IsPedLeadingAnyGroup`
/// - C++ signature: `BOOL _IS_PED_LEADING_ANY_GROUP(Entity p0, BOOL p1)`
#[doc(alias = "_IS_PED_LEADING_ANY_GROUP")]
#[doc(alias = "_IsPedLeadingAnyGroup")]
#[inline]
pub fn _is_ped_leading_any_group(p0: Entity, p1: bool) -> bool {
    invoke(0x185F1F0E6E889F30, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_IS_PED_USING_ACTION_MODE_2` — Native ID `0x518ED3FC144DF729` (`guide`).
///
/// - FiveM Lua alias: `_IsPedUsingActionMode2`
/// - C++ signature: `BOOL _IS_PED_USING_ACTION_MODE_2(Entity p0)`
#[doc(alias = "_IS_PED_USING_ACTION_MODE_2")]
#[doc(alias = "_IsPedUsingActionMode2")]
#[inline]
pub fn _is_ped_using_action_mode_2(p0: Entity) -> bool {
    invoke(0x518ED3FC144DF729, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_IS_PED_VISIBILITY_TRACKED` — Native ID `0x17786714AEFDCF83` (`guide`).
///
/// - FiveM Lua alias: `_IsPedVisibilityTracked`
/// - C++ signature: `BOOL _IS_PED_VISIBILITY_TRACKED(Entity p0)`
#[doc(alias = "_IS_PED_VISIBILITY_TRACKED")]
#[doc(alias = "_IsPedVisibilityTracked")]
#[inline]
pub fn _is_ped_visibility_tracked(p0: Entity) -> bool {
    invoke(0x17786714AEFDCF83, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_IS_SCENARIO_BLOCKING_AREA_VALID` — Native ID `0x144626C96E5A0634` (`guide`).
///
/// - FiveM Lua alias: `_IsScenarioBlockingAreaValid`
/// - C++ signature: `BOOL _IS_SCENARIO_BLOCKING_AREA_VALID(int p0)`
#[doc(alias = "_IS_SCENARIO_BLOCKING_AREA_VALID")]
#[doc(alias = "_IsScenarioBlockingAreaValid")]
#[inline]
pub fn _is_scenario_blocking_area_valid(p0: i32) -> bool {
    invoke(0x144626C96E5A0634, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_PED_APPLY_SPEECH_RELATIONSHIP` — Native ID `0x87B5595CE1FE8BFB` (`guide`).
///
/// - FiveM Lua alias: `_PedApplySpeechRelationship`
/// - C++ signature: `BOOL _PED_APPLY_SPEECH_RELATIONSHIP(Entity p0, Hash p1)`
#[doc(alias = "_PED_APPLY_SPEECH_RELATIONSHIP")]
#[doc(alias = "_PedApplySpeechRelationship")]
#[inline]
pub fn _ped_apply_speech_relationship(p0: Entity, p1: Hash) -> bool {
    invoke(0x87B5595CE1FE8BFB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_PED_CLEAR_LOCO_MOTION` — Native ID `0xD45080B26CA3091B` (`guide`).
///
/// - FiveM Lua alias: `_PedClearLocoMotion`
/// - C++ signature: `void _PED_CLEAR_LOCO_MOTION(Entity p0)`
#[doc(alias = "_PED_CLEAR_LOCO_MOTION")]
#[doc(alias = "_PedClearLocoMotion")]
#[inline]
pub fn _ped_clear_loco_motion(p0: Entity) {
    invoke(0xD45080B26CA3091B, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_PED_EMOTIONAL_PRESET_LOCO_MOTION` — Native ID `0xB74A8687554FAF25` (`guide`).
///
/// - FiveM Lua alias: `_PedEmotionalPresetLocoMotion`
/// - C++ signature: `void _PED_EMOTIONAL_PRESET_LOCO_MOTION(Entity p0, int p1, Entity p2, int p3, int p4)`
#[doc(alias = "_PED_EMOTIONAL_PRESET_LOCO_MOTION")]
#[doc(alias = "_PedEmotionalPresetLocoMotion")]
#[inline]
pub fn _ped_emotional_preset_loco_motion(p0: Entity, p1: i32, p2: Entity, p3: i32, p4: i32) {
    invoke(0xB74A8687554FAF25, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PED::_PED_REMOVE_SPEECH_RELATIONSHIP` — Native ID `0x21F60CB9D4B31E8F` (`guide`).
///
/// - FiveM Lua alias: `_PedRemoveSpeechRelationship`
/// - C++ signature: `void _PED_REMOVE_SPEECH_RELATIONSHIP(Entity p0, Hash p1)`
#[doc(alias = "_PED_REMOVE_SPEECH_RELATIONSHIP")]
#[doc(alias = "_PedRemoveSpeechRelationship")]
#[inline]
pub fn _ped_remove_speech_relationship(p0: Entity, p1: Hash) {
    invoke(0x21F60CB9D4B31E8F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_PED_SET_SIMPLE_PLAYER_MEMORY` — Native ID `0xCBD9917D3B6B3895` (`guide`).
///
/// - FiveM Lua alias: `_PedSetSimplePlayerMemory`
/// - C++ signature: `void _PED_SET_SIMPLE_PLAYER_MEMORY(Entity p0, int p1)`
#[doc(alias = "_PED_SET_SIMPLE_PLAYER_MEMORY")]
#[doc(alias = "_PedSetSimplePlayerMemory")]
#[inline]
pub fn _ped_set_simple_player_memory(p0: Entity, p1: i32) {
    invoke(0xCBD9917D3B6B3895, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_PED_WAS_KILLED_BY_HEADSHOT` — Native ID `0xCA87839BF9056B37` (`guide`).
///
/// - FiveM Lua alias: `_PedWasKilledByHeadshot`
/// - C++ signature: `BOOL _PED_WAS_KILLED_BY_HEADSHOT(Entity p0)`
#[doc(alias = "_PED_WAS_KILLED_BY_HEADSHOT")]
#[doc(alias = "_PedWasKilledByHeadshot")]
#[inline]
pub fn _ped_was_killed_by_headshot(p0: Entity) -> bool {
    invoke(0xCA87839BF9056B37, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_REMOVE_MOTION_TYPE_ASSET` — Native ID `0xBB6F93202184D4BE` (`guide`).
///
/// - FiveM Lua alias: `_RemoveMotionTypeAsset`
/// - C++ signature: `void _REMOVE_MOTION_TYPE_ASSET(Hash p0, Entity p1)`
#[doc(alias = "_REMOVE_MOTION_TYPE_ASSET")]
#[doc(alias = "_RemoveMotionTypeAsset")]
#[inline]
pub fn _remove_motion_type_asset(p0: Hash, p1: Entity) {
    invoke(0xBB6F93202184D4BE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REMOVE_PED_BLACKBOARD_BOOL` — Native ID `0xACC865CD59098413` (`guide`).
///
/// - FiveM Lua alias: `_RemovePedBlackboardBool`
/// - C++ signature: `void _REMOVE_PED_BLACKBOARD_BOOL(Entity p0, int p1)`
#[doc(alias = "_REMOVE_PED_BLACKBOARD_BOOL")]
#[doc(alias = "_RemovePedBlackboardBool")]
#[inline]
pub fn _remove_ped_blackboard_bool(p0: Entity, p1: i32) {
    invoke(0xACC865CD59098413, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REMOVE_PED_BLACKBOARD_FLOAT` — Native ID `0xE47FDF45BEEE761A` (`guide`).
///
/// - FiveM Lua alias: `_RemovePedBlackboardFloat`
/// - C++ signature: `void _REMOVE_PED_BLACKBOARD_FLOAT(Entity p0, int p1)`
#[doc(alias = "_REMOVE_PED_BLACKBOARD_FLOAT")]
#[doc(alias = "_RemovePedBlackboardFloat")]
#[inline]
pub fn _remove_ped_blackboard_float(p0: Entity, p1: i32) {
    invoke(0xE47FDF45BEEE761A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REMOVE_PED_BLACKBOARD_HASH` — Native ID `0xBDEA986FF1E8C879` (`guide`).
///
/// - FiveM Lua alias: `_RemovePedBlackboardHash`
/// - C++ signature: `void _REMOVE_PED_BLACKBOARD_HASH(Entity p0, int p1)`
#[doc(alias = "_REMOVE_PED_BLACKBOARD_HASH")]
#[doc(alias = "_RemovePedBlackboardHash")]
#[inline]
pub fn _remove_ped_blackboard_hash(p0: Entity, p1: i32) {
    invoke(0xBDEA986FF1E8C879, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REMOVE_PED_BLACKBOARD_INT` — Native ID `0x587EC1987E48ABD7` (`guide`).
///
/// - FiveM Lua alias: `_RemovePedBlackboardInt`
/// - C++ signature: `void _REMOVE_PED_BLACKBOARD_INT(Entity p0, int p1)`
#[doc(alias = "_REMOVE_PED_BLACKBOARD_INT")]
#[doc(alias = "_RemovePedBlackboardInt")]
#[inline]
pub fn _remove_ped_blackboard_int(p0: Entity, p1: i32) {
    invoke(0x587EC1987E48ABD7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REMOVE_PED_EMOTIONAL_PRESET` — Native ID `0xFE57DAA503C454E7` (`guide`).
///
/// - FiveM Lua alias: `_RemovePedEmotionalPreset`
/// - C++ signature: `void _REMOVE_PED_EMOTIONAL_PRESET(Entity p0, int p1)`
#[doc(alias = "_REMOVE_PED_EMOTIONAL_PRESET")]
#[doc(alias = "_RemovePedEmotionalPreset")]
#[inline]
pub fn _remove_ped_emotional_preset(p0: Entity, p1: i32) {
    invoke(0xFE57DAA503C454E7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REMOVE_PED_STAY_OUT_VOLUME` — Native ID `0x2D24BE0AF354BFB3` (`guide`).
///
/// - FiveM Lua alias: `_RemovePedStayOutVolume`
/// - C++ signature: `BOOL _REMOVE_PED_STAY_OUT_VOLUME(Entity p0, int p1)`
#[doc(alias = "_REMOVE_PED_STAY_OUT_VOLUME")]
#[doc(alias = "_RemovePedStayOutVolume")]
#[inline]
pub fn _remove_ped_stay_out_volume(p0: Entity, p1: i32) -> bool {
    invoke(0x2D24BE0AF354BFB3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REMOVE_TARGET` — Native ID `0xC2735C01B8F8163D` (`guide`).
///
/// - FiveM Lua alias: `_RemoveTarget`
/// - C++ signature: `void _REMOVE_TARGET(Entity p0, Entity p1)`
#[doc(alias = "_REMOVE_TARGET")]
#[doc(alias = "_RemoveTarget")]
#[inline]
pub fn _remove_target(p0: Entity, p1: Entity) {
    invoke(0xC2735C01B8F8163D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REQUEST_MOTION_TYPE_ASSET` — Native ID `0x656E61FC0815DAF4` (`guide`).
///
/// - FiveM Lua alias: `_RequestMotionTypeAsset`
/// - C++ signature: `void _REQUEST_MOTION_TYPE_ASSET(Hash p0, Entity p1)`
#[doc(alias = "_REQUEST_MOTION_TYPE_ASSET")]
#[doc(alias = "_RequestMotionTypeAsset")]
#[inline]
pub fn _request_motion_type_asset(p0: Hash, p1: Entity) {
    invoke(0x656E61FC0815DAF4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_REQUEST_PED_EMOTIONAL_PRESET` — Native ID `0x52E66EA0A3C3AA15` (`guide`).
///
/// - FiveM Lua alias: `_RequestPedEmotionalPreset`
/// - C++ signature: `void _REQUEST_PED_EMOTIONAL_PRESET(Entity p0, int p1)`
#[doc(alias = "_REQUEST_PED_EMOTIONAL_PRESET")]
#[doc(alias = "_RequestPedEmotionalPreset")]
#[inline]
pub fn _request_ped_emotional_preset(p0: Entity, p1: i32) {
    invoke(0x52E66EA0A3C3AA15, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_RESERVE_AMBIENT_PEDS` — Native ID `0x2570FD4B126A7D4C` (`guide`).
///
/// - FiveM Lua alias: `_ReserveAmbientPeds`
/// - C++ signature: `void _RESERVE_AMBIENT_PEDS(int p0)`
#[doc(alias = "_RESERVE_AMBIENT_PEDS")]
#[doc(alias = "_ReserveAmbientPeds")]
#[inline]
pub fn _reserve_ambient_peds(p0: i32) {
    invoke(0x2570FD4B126A7D4C, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_RESERVE_AMBIENT_PEDS_TOTAL` — Native ID `0xE01E29BB0FF71F45` (`guide`).
///
/// - FiveM Lua alias: `_ReserveAmbientPedsTotal`
/// - C++ signature: `void _RESERVE_AMBIENT_PEDS_TOTAL(int p0)`
#[doc(alias = "_RESERVE_AMBIENT_PEDS_TOTAL")]
#[doc(alias = "_ReserveAmbientPedsTotal")]
#[inline]
pub fn _reserve_ambient_peds_total(p0: i32) {
    invoke(0xE01E29BB0FF71F45, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_RESET_PED_STAMINA` — Native ID `0x38FC39F2C9AEC500` (`guide`).
///
/// - FiveM Lua alias: `_ResetPedStamina`
/// - C++ signature: `void _RESET_PED_STAMINA(Entity p0)`
#[doc(alias = "_RESET_PED_STAMINA")]
#[doc(alias = "_ResetPedStamina")]
#[inline]
pub fn _reset_ped_stamina(p0: Entity) {
    invoke(0x38FC39F2C9AEC500, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_RESTORE_PED_STAMINA` — Native ID `0x76405DE098A97F2F` (`guide`).
///
/// - FiveM Lua alias: `_RestorePedStamina`
/// - C++ signature: `void _RESTORE_PED_STAMINA(Entity p0, float p1)`
#[doc(alias = "_RESTORE_PED_STAMINA")]
#[doc(alias = "_RestorePedStamina")]
#[inline]
pub fn _restore_ped_stamina(p0: Entity, p1: f32) {
    invoke(0x76405DE098A97F2F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_ACCURACY_AGAINST_LOCAL_PLAYER_MODIFIER` — Native ID `0xE899752C3DD99559` (`guide`).
///
/// - FiveM Lua alias: `_SetAccuracyAgainstLocalPlayerModifier`
/// - C++ signature: `void _SET_ACCURACY_AGAINST_LOCAL_PLAYER_MODIFIER(Entity p0, float p1)`
#[doc(alias = "_SET_ACCURACY_AGAINST_LOCAL_PLAYER_MODIFIER")]
#[doc(alias = "_SetAccuracyAgainstLocalPlayerModifier")]
#[inline]
pub fn _set_accuracy_against_local_player_modifier(p0: Entity, p1: f32) {
    invoke(0xE899752C3DD99559, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME` — Native ID `0x1DF591DA54F2AAC0` (`guide`).
///
/// - FiveM Lua alias: `_SetAmbientPedDensityMultiplierThisFrame`
/// - C++ signature: `void _SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME(float p0)`
#[doc(alias = "_SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME")]
#[doc(alias = "_SetAmbientPedDensityMultiplierThisFrame")]
#[inline]
pub fn _set_ambient_ped_density_multiplier_this_frame(p0: f32) {
    invoke(0x1DF591DA54F2AAC0, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_SET_CURRENT_DEFENSE_AGAINST_PLAYERS_MODIFIER` — Native ID `0x02B214F5F961220E` (`guide`).
///
/// - FiveM Lua alias: `_SetCurrentDefenseAgainstPlayersModifier`
/// - C++ signature: `void _SET_CURRENT_DEFENSE_AGAINST_PLAYERS_MODIFIER(Entity p0, float p1)`
#[doc(alias = "_SET_CURRENT_DEFENSE_AGAINST_PLAYERS_MODIFIER")]
#[doc(alias = "_SetCurrentDefenseAgainstPlayersModifier")]
#[inline]
pub fn _set_current_defense_against_players_modifier(p0: Entity, p1: f32) {
    invoke(0x02B214F5F961220E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_FORMATION_AUTO_ASSIGN_POSITION` — Native ID `0xDFBB931DB8709466` (`guide`).
///
/// - FiveM Lua alias: `_SetFormationAutoAssignPosition`
/// - C++ signature: `void _SET_FORMATION_AUTO_ASSIGN_POSITION(Entity p0, BOOL p1)`
#[doc(alias = "_SET_FORMATION_AUTO_ASSIGN_POSITION")]
#[doc(alias = "_SetFormationAutoAssignPosition")]
#[inline]
pub fn _set_formation_auto_assign_position(p0: Entity, p1: bool) {
    invoke(0xDFBB931DB8709466, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_HEALTH_RECHARGE_MULTIPLIER` — Native ID `0x57C5EAAF21E4E6F8` (`guide`).
///
/// - FiveM Lua alias: `_SetHealthRechargeMultiplier`
/// - C++ signature: `void _SET_HEALTH_RECHARGE_MULTIPLIER(Entity p0, float p1)`
#[doc(alias = "_SET_HEALTH_RECHARGE_MULTIPLIER")]
#[doc(alias = "_SetHealthRechargeMultiplier")]
#[inline]
pub fn _set_health_recharge_multiplier(p0: Entity, p1: f32) {
    invoke(0x57C5EAAF21E4E6F8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_ACTIVATE_WOUND_EFFECT` — Native ID `0x18E46995002AB260` (`guide`).
///
/// - FiveM Lua alias: `_SetPedActivateWoundEffect`
/// - C++ signature: `void _SET_PED_ACTIVATE_WOUND_EFFECT(Entity p0, int p1, int p2, Vector3 p3, Vector3 p4, float p5)`
#[doc(alias = "_SET_PED_ACTIVATE_WOUND_EFFECT")]
#[doc(alias = "_SetPedActivateWoundEffect")]
#[inline]
pub fn _set_ped_activate_wound_effect(p0: Entity, p1: i32, p2: i32, p3: Vector3, p4: Vector3, p5: f32) {
    invoke(0x18E46995002AB260, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PED::_SET_PED_ACTIVE_PLAYER_TYPE` — Native ID `0x378F4D204D7A52F1` (`guide`).
///
/// - FiveM Lua alias: `_SetPedActivePlayerType`
/// - C++ signature: `void _SET_PED_ACTIVE_PLAYER_TYPE(Entity p0, Hash p1)`
#[doc(alias = "_SET_PED_ACTIVE_PLAYER_TYPE")]
#[doc(alias = "_SetPedActivePlayerType")]
#[inline]
pub fn _set_ped_active_player_type(p0: Entity, p1: Hash) {
    invoke(0x378F4D204D7A52F1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_BLACKBOARD_BOOL` — Native ID `0xE734F08A346BFE06` (`guide`).
///
/// - FiveM Lua alias: `_SetPedBlackboardBool`
/// - C++ signature: `void _SET_PED_BLACKBOARD_BOOL(Entity p0, int p1, BOOL p2, int p3)`
#[doc(alias = "_SET_PED_BLACKBOARD_BOOL")]
#[doc(alias = "_SetPedBlackboardBool")]
#[inline]
pub fn _set_ped_blackboard_bool(p0: Entity, p1: i32, p2: bool, p3: i32) {
    invoke(0xE734F08A346BFE06, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_SET_PED_BLACKBOARD_FLOAT` — Native ID `0xB0141D42BC83F724` (`guide`).
///
/// - FiveM Lua alias: `_SetPedBlackboardFloat`
/// - C++ signature: `void _SET_PED_BLACKBOARD_FLOAT(Entity p0, int p1, float p2, int p3)`
#[doc(alias = "_SET_PED_BLACKBOARD_FLOAT")]
#[doc(alias = "_SetPedBlackboardFloat")]
#[inline]
pub fn _set_ped_blackboard_float(p0: Entity, p1: i32, p2: f32, p3: i32) {
    invoke(0xB0141D42BC83F724, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_SET_PED_BLACKBOARD_HASH` — Native ID `0x30E9A1F2589D3629` (`guide`).
///
/// - FiveM Lua alias: `_SetPedBlackboardHash`
/// - C++ signature: `void _SET_PED_BLACKBOARD_HASH(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "_SET_PED_BLACKBOARD_HASH")]
#[doc(alias = "_SetPedBlackboardHash")]
#[inline]
pub fn _set_ped_blackboard_hash(p0: Entity, p1: i32, p2: i32, p3: i32) {
    invoke(0x30E9A1F2589D3629, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_SET_PED_BLACKBOARD_INT` — Native ID `0xB3C09450A0ACFEF3` (`guide`).
///
/// - FiveM Lua alias: `_SetPedBlackboardInt`
/// - C++ signature: `void _SET_PED_BLACKBOARD_INT(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "_SET_PED_BLACKBOARD_INT")]
#[doc(alias = "_SetPedBlackboardInt")]
#[inline]
pub fn _set_ped_blackboard_int(p0: Entity, p1: i32, p2: i32, p3: i32) {
    invoke(0xB3C09450A0ACFEF3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_SET_PED_BRAWLING_STYLE` — Native ID `0xD7732A927457C33B` (`guide`).
///
/// - FiveM Lua alias: `_SetPedBrawlingStyle`
/// - C++ signature: `void _SET_PED_BRAWLING_STYLE(Entity p0, Hash p1)`
#[doc(alias = "_SET_PED_BRAWLING_STYLE")]
#[doc(alias = "_SetPedBrawlingStyle")]
#[inline]
pub fn _set_ped_brawling_style(p0: Entity, p1: Hash) {
    invoke(0xD7732A927457C33B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_CAN_BE_LASSOED` — Native ID `0x20881BB60296BC49` (`guide`).
///
/// - FiveM Lua alias: `_SetPedCanBeLassoed`
/// - C++ signature: `void _SET_PED_CAN_BE_LASSOED(Entity p0, BOOL p1)`
#[doc(alias = "_SET_PED_CAN_BE_LASSOED")]
#[doc(alias = "_SetPedCanBeLassoed")]
#[inline]
pub fn _set_ped_can_be_lassoed(p0: Entity, p1: bool) {
    invoke(0x20881BB60296BC49, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_COMBAT_ATTRIBUTE_HASH` — Native ID `0xBE1B8DA3428AAFFE` (`guide`).
///
/// - FiveM Lua alias: `_SetPedCombatAttributeHash`
/// - C++ signature: `void _SET_PED_COMBAT_ATTRIBUTE_HASH(Entity p0, Hash p1)`
#[doc(alias = "_SET_PED_COMBAT_ATTRIBUTE_HASH")]
#[doc(alias = "_SetPedCombatAttributeHash")]
#[inline]
pub fn _set_ped_combat_attribute_hash(p0: Entity, p1: Hash) {
    invoke(0xBE1B8DA3428AAFFE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_COMBAT_BEHAVIOUR` — Native ID `0x8F444F566DC75C26` (`guide`).
///
/// - FiveM Lua alias: `_SetPedCombatBehaviour`
/// - C++ signature: `void _SET_PED_COMBAT_BEHAVIOUR(Entity p0, Hash p1)`
#[doc(alias = "_SET_PED_COMBAT_BEHAVIOUR")]
#[doc(alias = "_SetPedCombatBehaviour")]
#[inline]
pub fn _set_ped_combat_behaviour(p0: Entity, p1: Hash) {
    invoke(0x8F444F566DC75C26, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_COMBAT_STYLE` — Native ID `0x8BC575A37533FAF9` (`guide`).
///
/// - FiveM Lua alias: `_SetPedCombatStyle`
/// - C++ signature: `void _SET_PED_COMBAT_STYLE(Entity p0, Hash p1, int p2, float p3)`
#[doc(alias = "_SET_PED_COMBAT_STYLE")]
#[doc(alias = "_SetPedCombatStyle")]
#[inline]
pub fn _set_ped_combat_style(p0: Entity, p1: Hash, p2: i32, p3: f32) {
    invoke(0x8BC575A37533FAF9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PED::_SET_PED_COMBAT_STYLE_MOD` — Native ID `0x5917EB1574E171CA` (`guide`).
///
/// - FiveM Lua alias: `_SetPedCombatStyleMod`
/// - C++ signature: `void _SET_PED_COMBAT_STYLE_MOD(Entity p0, Hash p1, float p2)`
#[doc(alias = "_SET_PED_COMBAT_STYLE_MOD")]
#[doc(alias = "_SetPedCombatStyleMod")]
#[inline]
pub fn _set_ped_combat_style_mod(p0: Entity, p1: Hash, p2: f32) {
    invoke(0x5917EB1574E171CA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_SET_PED_DAMAGE_CLEANLINESS` — Native ID `0xFE57F85A8AD78DFE` (`guide`).
///
/// - FiveM Lua alias: `_SetPedDamageCleanliness`
/// - C++ signature: `void _SET_PED_DAMAGE_CLEANLINESS(Entity p0, int p1)`
#[doc(alias = "_SET_PED_DAMAGE_CLEANLINESS")]
#[doc(alias = "_SetPedDamageCleanliness")]
#[inline]
pub fn _set_ped_damage_cleanliness(p0: Entity, p1: i32) {
    invoke(0xFE57F85A8AD78DFE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_DEFENSIVE_SPHERE_ATTACHED_TO_ENTITY` — Native ID `0x9BF4C613E7ABDE83` (`guide`).
///
/// - FiveM Lua alias: `_SetPedDefensiveSphereAttachedToEntity`
/// - C++ signature: `void _SET_PED_DEFENSIVE_SPHERE_ATTACHED_TO_ENTITY(Entity p0, Entity p1, Vector3 p2, float p3, BOOL p4, BOOL p5)`
#[doc(alias = "_SET_PED_DEFENSIVE_SPHERE_ATTACHED_TO_ENTITY")]
#[doc(alias = "_SetPedDefensiveSphereAttachedToEntity")]
#[inline]
pub fn _set_ped_defensive_sphere_attached_to_entity(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: bool, p5: bool) {
    invoke(0x9BF4C613E7ABDE83, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PED::_SET_PED_DESIRED_LOCO_MOTION_TYPE` — Native ID `0x13334B63760A1852` (`guide`).
///
/// - FiveM Lua alias: `_SetPedDesiredLocoMotionType`
/// - C++ signature: `void _SET_PED_DESIRED_LOCO_MOTION_TYPE(Entity p0, int p1)`
#[doc(alias = "_SET_PED_DESIRED_LOCO_MOTION_TYPE")]
#[doc(alias = "_SetPedDesiredLocoMotionType")]
#[inline]
pub fn _set_ped_desired_loco_motion_type(p0: Entity, p1: i32) {
    invoke(0x13334B63760A1852, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_DESIRES_GROUP` — Native ID `0x9985AF28452D5CEE` (`guide`).
///
/// - FiveM Lua alias: `_SetPedDesiresGroup`
/// - C++ signature: `void _SET_PED_DESIRES_GROUP(Entity p0, BOOL p1)`
#[doc(alias = "_SET_PED_DESIRES_GROUP")]
#[doc(alias = "_SetPedDesiresGroup")]
#[inline]
pub fn _set_ped_desires_group(p0: Entity, p1: bool) {
    invoke(0x9985AF28452D5CEE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_DRUNKNESS` — Native ID `0xA4FB052CBF9330AA` (`guide`).
///
/// - FiveM Lua alias: `_SetPedDrunkness`
/// - C++ signature: `void _SET_PED_DRUNKNESS(Entity p0, BOOL p1, float p2)`
#[doc(alias = "_SET_PED_DRUNKNESS")]
#[doc(alias = "_SetPedDrunkness")]
#[inline]
pub fn _set_ped_drunkness(p0: Entity, p1: bool, p2: f32) {
    invoke(0xA4FB052CBF9330AA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_SET_PED_HEADSHOT_DAMAGE_MULTIPLIER` — Native ID `0xDC4745A9D456E737` (`guide`).
///
/// - FiveM Lua alias: `_SetPedHeadshotDamageMultiplier`
/// - C++ signature: `void _SET_PED_HEADSHOT_DAMAGE_MULTIPLIER(Entity p0, float p1)`
#[doc(alias = "_SET_PED_HEADSHOT_DAMAGE_MULTIPLIER")]
#[doc(alias = "_SetPedHeadshotDamageMultiplier")]
#[inline]
pub fn _set_ped_headshot_damage_multiplier(p0: Entity, p1: f32) {
    invoke(0xDC4745A9D456E737, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_HEALTH_CONFIG` — Native ID `0xFC4BC5C80947D031` (`guide`).
///
/// - FiveM Lua alias: `_SetPedHealthConfig`
/// - C++ signature: `void _SET_PED_HEALTH_CONFIG(Entity p0, Hash p1)`
#[doc(alias = "_SET_PED_HEALTH_CONFIG")]
#[doc(alias = "_SetPedHealthConfig")]
#[inline]
pub fn _set_ped_health_config(p0: Entity, p1: Hash) {
    invoke(0xFC4BC5C80947D031, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_INCAPACITATION_FLAGS` — Native ID `0x307E45B8298490C4` (`guide`).
///
/// - FiveM Lua alias: `_SetPedIncapacitationFlags`
/// - C++ signature: `void _SET_PED_INCAPACITATION_FLAGS(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_SET_PED_INCAPACITATION_FLAGS")]
#[doc(alias = "_SetPedIncapacitationFlags")]
#[inline]
pub fn _set_ped_incapacitation_flags(p0: Entity, p1: i32, p2: bool) {
    invoke(0x307E45B8298490C4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_SET_PED_INTERACTION_PERSONALITY` — Native ID `0xF8EFA055DB37D109` (`guide`).
///
/// - FiveM Lua alias: `_SetPedInteractionPersonality`
/// - C++ signature: `void _SET_PED_INTERACTION_PERSONALITY(Entity p0, Hash p1)`
#[doc(alias = "_SET_PED_INTERACTION_PERSONALITY")]
#[doc(alias = "_SetPedInteractionPersonality")]
#[inline]
pub fn _set_ped_interaction_personality(p0: Entity, p1: Hash) {
    invoke(0xF8EFA055DB37D109, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_MELEE_ACTION` — Native ID `0xC8E38BF83B750BDF` (`guide`).
///
/// - FiveM Lua alias: `_SetPedMeleeAction`
/// - C++ signature: `BOOL _SET_PED_MELEE_ACTION(Entity p0, Hash p1)`
#[doc(alias = "_SET_PED_MELEE_ACTION")]
#[doc(alias = "_SetPedMeleeAction")]
#[inline]
pub fn _set_ped_melee_action(p0: Entity, p1: Hash) -> bool {
    invoke(0xC8E38BF83B750BDF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_PERSONALITY` — Native ID `0x52D2DBC84749BCF1` (`guide`).
///
/// - FiveM Lua alias: `_SetPedPersonality`
/// - C++ signature: `void _SET_PED_PERSONALITY(Entity p0, Hash p1)`
#[doc(alias = "_SET_PED_PERSONALITY")]
#[doc(alias = "_SetPedPersonality")]
#[inline]
pub fn _set_ped_personality(p0: Entity, p1: Hash) {
    invoke(0x52D2DBC84749BCF1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_RAGDOLL_BONE_SCALE` — Native ID `0x703C39E53E856B33` (`guide`).
///
/// - FiveM Lua alias: `_SetPedRagdollBoneScale`
/// - C++ signature: `void _SET_PED_RAGDOLL_BONE_SCALE(Entity p0, int p1, Vector3 p2)`
#[doc(alias = "_SET_PED_RAGDOLL_BONE_SCALE")]
#[doc(alias = "_SetPedRagdollBoneScale")]
#[inline]
pub fn _set_ped_ragdoll_bone_scale(p0: Entity, p1: i32, p2: Vector3) {
    invoke(0x703C39E53E856B33, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_SET_PED_VOICE_VOLUME` — Native ID `0xDBD39D942FA529E0` (`guide`).
///
/// - FiveM Lua alias: `_SetPedVoiceVolume`
/// - C++ signature: `void _SET_PED_VOICE_VOLUME(Entity p0, float p1)`
#[doc(alias = "_SET_PED_VOICE_VOLUME")]
#[doc(alias = "_SetPedVoiceVolume")]
#[inline]
pub fn _set_ped_voice_volume(p0: Entity, p1: f32) {
    invoke(0xDBD39D942FA529E0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PED_WETNESS_AMOUNT` — Native ID `0x8F175D3406300A44` (`guide`).
///
/// - FiveM Lua alias: `_SetPedWetnessAmount`
/// - C++ signature: `void _SET_PED_WETNESS_AMOUNT(Entity p0, float p1)`
#[doc(alias = "_SET_PED_WETNESS_AMOUNT")]
#[doc(alias = "_SetPedWetnessAmount")]
#[inline]
pub fn _set_ped_wetness_amount(p0: Entity, p1: f32) {
    invoke(0x8F175D3406300A44, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_PLAYER_GREET_DISABLED_FOR_PED` — Native ID `0xEAC984ABE6E8C3C0` (`guide`).
///
/// - FiveM Lua alias: `_SetPlayerGreetDisabledForPed`
/// - C++ signature: `void _SET_PLAYER_GREET_DISABLED_FOR_PED(Entity p0, int p1, int p2)`
#[doc(alias = "_SET_PLAYER_GREET_DISABLED_FOR_PED")]
#[doc(alias = "_SetPlayerGreetDisabledForPed")]
#[inline]
pub fn _set_player_greet_disabled_for_ped(p0: Entity, p1: i32, p2: i32) {
    invoke(0xEAC984ABE6E8C3C0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_SET_REMOVE_PED_NETWORKED` — Native ID `0x0AA5AD4EC65D03A5` (`guide`).
///
/// - FiveM Lua alias: `_SetRemovePedNetworked`
/// - C++ signature: `void _SET_REMOVE_PED_NETWORKED(Entity p0, int p1)`
#[doc(alias = "_SET_REMOVE_PED_NETWORKED")]
#[doc(alias = "_SetRemovePedNetworked")]
#[inline]
pub fn _set_remove_ped_networked(p0: Entity, p1: i32) {
    invoke(0x0AA5AD4EC65D03A5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_STAGED_PED_FLAG` — Native ID `0x45F42D03FD7184C4` (`guide`).
///
/// - FiveM Lua alias: `_SetStagedPedFlag`
/// - C++ signature: `void _SET_STAGED_PED_FLAG(Entity p0)`
#[doc(alias = "_SET_STAGED_PED_FLAG")]
#[doc(alias = "_SetStagedPedFlag")]
#[inline]
pub fn _set_staged_ped_flag(p0: Entity) {
    invoke(0x45F42D03FD7184C4, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_SET_STAMINA_DEPLETION_MULTIPLIER` — Native ID `0x7A276DB410A5C2DD` (`guide`).
///
/// - FiveM Lua alias: `_SetStaminaDepletionMultiplier`
/// - C++ signature: `void _SET_STAMINA_DEPLETION_MULTIPLIER(Entity p0, float p1)`
#[doc(alias = "_SET_STAMINA_DEPLETION_MULTIPLIER")]
#[doc(alias = "_SetStaminaDepletionMultiplier")]
#[inline]
pub fn _set_stamina_depletion_multiplier(p0: Entity, p1: f32) {
    invoke(0x7A276DB410A5C2DD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_STAMINA_RECHARGE_MULTIPLIER` — Native ID `0xC5754B5BCBA36066` (`guide`).
///
/// - FiveM Lua alias: `_SetStaminaRechargeMultiplier`
/// - C++ signature: `void _SET_STAMINA_RECHARGE_MULTIPLIER(Entity p0, float p1)`
#[doc(alias = "_SET_STAMINA_RECHARGE_MULTIPLIER")]
#[doc(alias = "_SetStaminaRechargeMultiplier")]
#[inline]
pub fn _set_stamina_recharge_multiplier(p0: Entity, p1: f32) {
    invoke(0xC5754B5BCBA36066, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SET_TOTAL_PED_DAMAGE_FROM_AI` — Native ID `0x46EC379F8C4906F8` (`guide`).
///
/// - FiveM Lua alias: `_SetTotalPedDamageFromAi`
/// - C++ signature: `void _SET_TOTAL_PED_DAMAGE_FROM_AI(Entity p0, float p1)`
#[doc(alias = "_SET_TOTAL_PED_DAMAGE_FROM_AI")]
#[doc(alias = "_SetTotalPedDamageFromAi")]
#[inline]
pub fn _set_total_ped_damage_from_ai(p0: Entity, p1: f32) {
    invoke(0x46EC379F8C4906F8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_SHOOT_TRIGGER_AT_COORDS` — Native ID `0xEAAB194FB3A80D82` (`guide`).
///
/// - FiveM Lua alias: `_ShootTriggerAtCoords`
/// - C++ signature: `Entity _SHOOT_TRIGGER_AT_COORDS(Entity p0, Vector3 p1, BOOL p2, float p3, int p4, float p5)`
#[doc(alias = "_SHOOT_TRIGGER_AT_COORDS")]
#[doc(alias = "_ShootTriggerAtCoords")]
#[inline]
pub fn _shoot_trigger_at_coords(p0: Entity, p1: Vector3, p2: bool, p3: f32, p4: i32, p5: f32) -> Entity {
    invoke(0xEAAB194FB3A80D82, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PED::_TOGGLE_PLAYER_PED_FLINCH` — Native ID `0xD4EBCC4AF61C873A` (`guide`).
///
/// - FiveM Lua alias: `_TogglePlayerPedFlinch`
/// - C++ signature: `void _TOGGLE_PLAYER_PED_FLINCH(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "_TOGGLE_PLAYER_PED_FLINCH")]
#[doc(alias = "_TogglePlayerPedFlinch")]
#[inline]
pub fn _toggle_player_ped_flinch(p0: Entity, p1: Vector3, p2: f32) {
    invoke(0xD4EBCC4AF61C873A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PED::_UNRESERVE_AMBIENT_PEDS` — Native ID `0x859AE38E82B18F59` (`guide`).
///
/// - FiveM Lua alias: `_UnreserveAmbientPeds`
/// - C++ signature: `void _UNRESERVE_AMBIENT_PEDS(int p0)`
#[doc(alias = "_UNRESERVE_AMBIENT_PEDS")]
#[doc(alias = "_UnreserveAmbientPeds")]
#[inline]
pub fn _unreserve_ambient_peds(p0: i32) {
    invoke(0x859AE38E82B18F59, |args| {
        push_arg(args, &p0);
    })
}

/// `PED::_UPDATE_PED_WOUND_EFFECT` — Native ID `0x726EE0B6994E3488` (`guide`).
///
/// - FiveM Lua alias: `_UpdatePedWoundEffect`
/// - C++ signature: `void _UPDATE_PED_WOUND_EFFECT(Entity p0, float p1)`
#[doc(alias = "_UPDATE_PED_WOUND_EFFECT")]
#[doc(alias = "_UpdatePedWoundEffect")]
#[inline]
pub fn _update_ped_wound_effect(p0: Entity, p1: f32) {
    invoke(0x726EE0B6994E3488, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PED::_WARP_PED_OUT_OF_VEHICLE` — Native ID `0x44C88ED01F49E127` (`guide`).
///
/// - FiveM Lua alias: `_WarpPedOutOfVehicle`
/// - C++ signature: `void _WARP_PED_OUT_OF_VEHICLE(Entity p0)`
#[doc(alias = "_WARP_PED_OUT_OF_VEHICLE")]
#[doc(alias = "_WarpPedOutOfVehicle")]
#[inline]
pub fn _warp_ped_out_of_vehicle(p0: Entity) {
    invoke(0x44C88ED01F49E127, |args| {
        push_arg(args, &p0);
    })
}
