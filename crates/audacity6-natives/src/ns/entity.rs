//! GTA VI `ENTITY` native functions (308 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `ENTITY::APPLY_FORCE_TO_ENTITY` — Native ID `0xCCC0F63B0EA170A2` (`corroborated`).
///
/// - FiveM Lua alias: `ApplyForceToEntity`
/// - C++ signature: `void APPLY_FORCE_TO_ENTITY(Entity p0, int p1, Vector3 p2, Vector3 p3, int p4, BOOL p5, BOOL p6, BOOL p7, BOOL p8, BOOL p9)`
#[doc(alias = "APPLY_FORCE_TO_ENTITY")]
#[doc(alias = "ApplyForceToEntity")]
#[inline]
pub fn apply_force_to_entity(p0: Entity, p1: i32, p2: Vector3, p3: Vector3, p4: i32, p5: bool, p6: bool, p7: bool, p8: bool, p9: bool) {
    invoke(0xCCC0F63B0EA170A2, |args| {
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
    })
}

/// `ENTITY::APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS` — Native ID `0xACCB24C8CE258313` (`corroborated`).
///
/// - FiveM Lua alias: `ApplyForceToEntityCenterOfMass`
/// - C++ signature: `void APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS(Entity p0, int p1, Vector3 p2, BOOL p3, BOOL p4, BOOL p5, BOOL p6)`
#[doc(alias = "APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS")]
#[doc(alias = "ApplyForceToEntityCenterOfMass")]
#[inline]
pub fn apply_force_to_entity_center_of_mass(p0: Entity, p1: i32, p2: Vector3, p3: bool, p4: bool, p5: bool, p6: bool) {
    invoke(0xACCB24C8CE258313, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `ENTITY::ATTACH_ENTITY_TO_ENTITY` — Native ID `0x54F86920946442C7` (`corroborated`).
///
/// - FiveM Lua alias: `AttachEntityToEntity`
/// - C++ signature: `void ATTACH_ENTITY_TO_ENTITY(Entity p0, Entity p1, int p2, Vector3 p3, Vector3 p4, BOOL p5, BOOL p6, BOOL p7, BOOL p8, int p9)`
#[doc(alias = "ATTACH_ENTITY_TO_ENTITY")]
#[doc(alias = "AttachEntityToEntity")]
#[inline]
pub fn attach_entity_to_entity(p0: Entity, p1: Entity, p2: i32, p3: Vector3, p4: Vector3, p5: bool, p6: bool, p7: bool, p8: bool, p9: i32) {
    invoke(0x54F86920946442C7, |args| {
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
    })
}

/// `ENTITY::ATTACH_ENTITY_TO_ENTITY_PHYSICALLY` — Native ID `0x5E9BCB7E49D65BC3` (`corroborated`).
///
/// - FiveM Lua alias: `AttachEntityToEntityPhysically`
/// - C++ signature: `void ATTACH_ENTITY_TO_ENTITY_PHYSICALLY(Entity p0, int p1)`
#[doc(alias = "ATTACH_ENTITY_TO_ENTITY_PHYSICALLY")]
#[doc(alias = "AttachEntityToEntityPhysically")]
#[inline]
pub fn attach_entity_to_entity_physically(p0: Entity, p1: i32) {
    invoke(0x5E9BCB7E49D65BC3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::CLEAR_ENTITY_LAST_DAMAGE_ENTITY` — Native ID `0xB23102F044E65382` (`corroborated`).
///
/// - FiveM Lua alias: `ClearEntityLastDamageEntity`
/// - C++ signature: `void CLEAR_ENTITY_LAST_DAMAGE_ENTITY(Entity p0)`
#[doc(alias = "CLEAR_ENTITY_LAST_DAMAGE_ENTITY")]
#[doc(alias = "ClearEntityLastDamageEntity")]
#[inline]
pub fn clear_entity_last_damage_entity(p0: Entity) {
    invoke(0xB23102F044E65382, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::CREATE_MODEL_HIDE` — Native ID `0x04C3BBD9F967B74C` (`corroborated`).
///
/// - FiveM Lua alias: `CreateModelHide`
/// - C++ signature: `void CREATE_MODEL_HIDE(Vector3 p0, float p1, Hash p2, BOOL p3, BOOL p4)`
#[doc(alias = "CREATE_MODEL_HIDE")]
#[doc(alias = "CreateModelHide")]
#[inline]
pub fn create_model_hide(p0: Vector3, p1: f32, p2: Hash, p3: bool, p4: bool) {
    invoke(0x04C3BBD9F967B74C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::CREATE_MODEL_HIDE_EXCLUDING_SCRIPT_OBJECTS` — Native ID `0x65554E822EC9F6F5` (`corroborated`).
///
/// - FiveM Lua alias: `CreateModelHideExcludingScriptObjects`
/// - C++ signature: `void CREATE_MODEL_HIDE_EXCLUDING_SCRIPT_OBJECTS(Vector3 p0, float p1, Hash p2, BOOL p3)`
#[doc(alias = "CREATE_MODEL_HIDE_EXCLUDING_SCRIPT_OBJECTS")]
#[doc(alias = "CreateModelHideExcludingScriptObjects")]
#[inline]
pub fn create_model_hide_excluding_script_objects(p0: Vector3, p1: f32, p2: Hash, p3: bool) {
    invoke(0x65554E822EC9F6F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::CREATE_MODEL_SWAP` — Native ID `0xDF490A53EF4DDE7C` (`corroborated`).
///
/// - FiveM Lua alias: `CreateModelSwap`
/// - C++ signature: `void CREATE_MODEL_SWAP(Vector3 p0, float p1, Hash p2, Hash p3, BOOL p4)`
#[doc(alias = "CREATE_MODEL_SWAP")]
#[doc(alias = "CreateModelSwap")]
#[inline]
pub fn create_model_swap(p0: Vector3, p1: f32, p2: Hash, p3: Hash, p4: bool) {
    invoke(0xDF490A53EF4DDE7C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::DELETE_ENTITY` — Native ID `0x42E65B68B32C7387` (`corroborated`).
///
/// - FiveM Lua alias: `DeleteEntity`
/// - C++ signature: `void DELETE_ENTITY(Any p0)`
#[doc(alias = "DELETE_ENTITY")]
#[doc(alias = "DeleteEntity")]
#[inline]
pub fn delete_entity(p0: Any) {
    invoke(0x42E65B68B32C7387, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::DETACH_ENTITY` — Native ID `0x4071352C9B321629` (`corroborated`).
///
/// - FiveM Lua alias: `DetachEntity`
/// - C++ signature: `void DETACH_ENTITY(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "DETACH_ENTITY")]
#[doc(alias = "DetachEntity")]
#[inline]
pub fn detach_entity(p0: Entity, p1: bool, p2: bool) {
    invoke(0x4071352C9B321629, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::DOES_ENTITY_BELONG_TO_THIS_SCRIPT` — Native ID `0x341ECCCD9DD4E67F` (`corroborated`).
///
/// - FiveM Lua alias: `DoesEntityBelongToThisScript`
/// - C++ signature: `BOOL DOES_ENTITY_BELONG_TO_THIS_SCRIPT(Entity p0)`
#[doc(alias = "DOES_ENTITY_BELONG_TO_THIS_SCRIPT")]
#[doc(alias = "DoesEntityBelongToThisScript")]
#[inline]
pub fn does_entity_belong_to_this_script(p0: Entity) -> bool {
    invoke(0x341ECCCD9DD4E67F, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::DOES_ENTITY_EXIST` — Native ID `0xD1F0E9882BD42914` (`corroborated`).
///
/// - FiveM Lua alias: `DoesEntityExist`
/// - C++ signature: `BOOL DOES_ENTITY_EXIST(Entity p0)`
#[doc(alias = "DOES_ENTITY_EXIST")]
#[doc(alias = "DoesEntityExist")]
#[inline]
pub fn does_entity_exist(p0: Entity) -> bool {
    invoke(0xD1F0E9882BD42914, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::DOES_ENTITY_HAVE_DRAWABLE` — Native ID `0x5650E9B5DFB780F2` (`corroborated`).
///
/// - FiveM Lua alias: `DoesEntityHaveDrawable`
/// - C++ signature: `BOOL DOES_ENTITY_HAVE_DRAWABLE(Entity p0)`
#[doc(alias = "DOES_ENTITY_HAVE_DRAWABLE")]
#[doc(alias = "DoesEntityHaveDrawable")]
#[inline]
pub fn does_entity_have_drawable(p0: Entity) -> bool {
    invoke(0x5650E9B5DFB780F2, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::DOES_ENTITY_HAVE_PHYSICS` — Native ID `0x4D5F4AE35AED4C0E` (`corroborated`).
///
/// - FiveM Lua alias: `DoesEntityHavePhysics`
/// - C++ signature: `BOOL DOES_ENTITY_HAVE_PHYSICS(Entity p0)`
#[doc(alias = "DOES_ENTITY_HAVE_PHYSICS")]
#[doc(alias = "DoesEntityHavePhysics")]
#[inline]
pub fn does_entity_have_physics(p0: Entity) -> bool {
    invoke(0x4D5F4AE35AED4C0E, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::FORCE_ENTITY_AI_AND_ANIMATION_UPDATE` — Native ID `0xC2B0E577B36169B8` (`corroborated`).
///
/// - FiveM Lua alias: `ForceEntityAiAndAnimationUpdate`
/// - C++ signature: `void FORCE_ENTITY_AI_AND_ANIMATION_UPDATE(Entity p0, BOOL p1)`
#[doc(alias = "FORCE_ENTITY_AI_AND_ANIMATION_UPDATE")]
#[doc(alias = "ForceEntityAiAndAnimationUpdate")]
#[inline]
pub fn force_entity_ai_and_animation_update(p0: Entity, p1: bool) {
    invoke(0xC2B0E577B36169B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::FREEZE_ENTITY_POSITION` — Native ID `0x294E68AB82610485` (`corroborated`).
///
/// - FiveM Lua alias: `FreezeEntityPosition`
/// - C++ signature: `void FREEZE_ENTITY_POSITION(Entity p0, BOOL p1)`
#[doc(alias = "FREEZE_ENTITY_POSITION")]
#[doc(alias = "FreezeEntityPosition")]
#[inline]
pub fn freeze_entity_position(p0: Entity, p1: bool) {
    invoke(0x294E68AB82610485, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_CARRIABLE_ENTITY_STATE` — Native ID `0x3C9102249E6EBDF6` (`corroborated`).
///
/// - FiveM Lua alias: `GetCarriableEntityState`
/// - C++ signature: `Hash GET_CARRIABLE_ENTITY_STATE(Entity p0)`
#[doc(alias = "GET_CARRIABLE_ENTITY_STATE")]
#[doc(alias = "GetCarriableEntityState")]
#[inline]
pub fn get_carriable_entity_state(p0: Entity) -> Hash {
    invoke(0x3C9102249E6EBDF6, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_ALPHA` — Native ID `0xB050D415E44AFE9D` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityAlpha`
/// - C++ signature: `int GET_ENTITY_ALPHA(Entity p0)`
#[doc(alias = "GET_ENTITY_ALPHA")]
#[doc(alias = "GetEntityAlpha")]
#[inline]
pub fn get_entity_alpha(p0: Entity) -> i32 {
    invoke(0xB050D415E44AFE9D, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_ANIM_CURRENT_TIME` — Native ID `0x61D7758C9D8ADFC7` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityAnimCurrentTime`
/// - C++ signature: `float GET_ENTITY_ANIM_CURRENT_TIME(Entity p0, int p1, int p2)`
#[doc(alias = "GET_ENTITY_ANIM_CURRENT_TIME")]
#[doc(alias = "GetEntityAnimCurrentTime")]
#[inline]
pub fn get_entity_anim_current_time(p0: Entity, p1: i32, p2: i32) -> f32 {
    invoke(0x61D7758C9D8ADFC7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::GET_ENTITY_ATTACHED_TO` — Native ID `0x75A99B7EA928EC77` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityAttachedTo`
/// - C++ signature: `Entity GET_ENTITY_ATTACHED_TO(Entity p0)`
#[doc(alias = "GET_ENTITY_ATTACHED_TO")]
#[doc(alias = "GetEntityAttachedTo")]
#[inline]
pub fn get_entity_attached_to(p0: Entity) -> Entity {
    invoke(0x75A99B7EA928EC77, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_BONE_INDEX_BY_NAME` — Native ID `0x3893EDB145357016` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityBoneIndexByName`
/// - C++ signature: `int GET_ENTITY_BONE_INDEX_BY_NAME(Entity p0, int p1)`
#[doc(alias = "GET_ENTITY_BONE_INDEX_BY_NAME")]
#[doc(alias = "GetEntityBoneIndexByName")]
#[inline]
pub fn get_entity_bone_index_by_name(p0: Entity, p1: i32) -> i32 {
    invoke(0x3893EDB145357016, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_ENTITY_CAN_BE_DAMAGED` — Native ID `0x0D0FFA028A20618C` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityCanBeDamaged`
/// - C++ signature: `BOOL GET_ENTITY_CAN_BE_DAMAGED(Entity p0)`
#[doc(alias = "GET_ENTITY_CAN_BE_DAMAGED")]
#[doc(alias = "GetEntityCanBeDamaged")]
#[inline]
pub fn get_entity_can_be_damaged(p0: Entity) -> bool {
    invoke(0x0D0FFA028A20618C, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_COLLISION_DISABLED` — Native ID `0xF0BA562555D0522C` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityCollisionDisabled`
/// - C++ signature: `BOOL GET_ENTITY_COLLISION_DISABLED(Entity p0)`
#[doc(alias = "GET_ENTITY_COLLISION_DISABLED")]
#[doc(alias = "GetEntityCollisionDisabled")]
#[inline]
pub fn get_entity_collision_disabled(p0: Entity) -> bool {
    invoke(0xF0BA562555D0522C, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_COORDS` — Native ID `0x6C660BB25792A0F9` (`verified-medium`).
///
/// - FiveM Lua alias: `GetEntityCoords`
/// - C++ signature: `Vector3 GET_ENTITY_COORDS(Entity p0, BOOL p1)`
#[doc(alias = "GET_ENTITY_COORDS")]
#[doc(alias = "GetEntityCoords")]
#[inline]
pub fn get_entity_coords(p0: Entity, p1: bool) -> Vector3 {
    invoke(0x6C660BB25792A0F9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_ENTITY_FORWARD_VECTOR` — Native ID `0xA44F6468DBED263F` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityForwardVector`
/// - C++ signature: `Vector3 GET_ENTITY_FORWARD_VECTOR(Entity p0)`
#[doc(alias = "GET_ENTITY_FORWARD_VECTOR")]
#[doc(alias = "GetEntityForwardVector")]
#[inline]
pub fn get_entity_forward_vector(p0: Entity) -> Vector3 {
    invoke(0xA44F6468DBED263F, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_HEADING` — Native ID `0x91D0AAF83DCF226A` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityHeading`
/// - C++ signature: `float GET_ENTITY_HEADING(Entity p0)`
#[doc(alias = "GET_ENTITY_HEADING")]
#[doc(alias = "GetEntityHeading")]
#[inline]
pub fn get_entity_heading(p0: Entity) -> f32 {
    invoke(0x91D0AAF83DCF226A, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_HEALTH` — Native ID `0x158C3F087DC97878` (`verified-high`).
///
/// - FiveM Lua alias: `GetEntityHealth`
/// - C++ signature: `int GET_ENTITY_HEALTH(Entity p0)`
#[doc(alias = "GET_ENTITY_HEALTH")]
#[doc(alias = "GetEntityHealth")]
#[inline]
pub fn get_entity_health(p0: Entity) -> i32 {
    invoke(0x158C3F087DC97878, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_HEIGHT` — Native ID `0xBB8B4C8AD6921437` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityHeight`
/// - C++ signature: `float GET_ENTITY_HEIGHT(Entity p0, Vector3 p1, BOOL p2, BOOL p3)`
#[doc(alias = "GET_ENTITY_HEIGHT")]
#[doc(alias = "GetEntityHeight")]
#[inline]
pub fn get_entity_height(p0: Entity, p1: Vector3, p2: bool, p3: bool) -> f32 {
    invoke(0xBB8B4C8AD6921437, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::GET_ENTITY_HEIGHT_ABOVE_GROUND` — Native ID `0x5F709C16F2C4A451` (`verified-medium`).
///
/// - FiveM Lua alias: `GetEntityHeightAboveGround`
/// - C++ signature: `float GET_ENTITY_HEIGHT_ABOVE_GROUND(Entity p0, BOOL p1)`
#[doc(alias = "GET_ENTITY_HEIGHT_ABOVE_GROUND")]
#[doc(alias = "GetEntityHeightAboveGround")]
#[inline]
pub fn get_entity_height_above_ground(p0: Entity, p1: bool) -> f32 {
    invoke(0x5F709C16F2C4A451, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_ENTITY_LOD_DIST` — Native ID `0xD56B797C20DBF2F3` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityLodDist`
/// - C++ signature: `int GET_ENTITY_LOD_DIST(Entity p0)`
#[doc(alias = "GET_ENTITY_LOD_DIST")]
#[doc(alias = "GetEntityLodDist")]
#[inline]
pub fn get_entity_lod_dist(p0: Entity) -> i32 {
    invoke(0xD56B797C20DBF2F3, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_MAX_HEALTH` — Native ID `0x92E8F3C3EA28A89F` (`verified-high`).
///
/// - FiveM Lua alias: `GetEntityMaxHealth`
/// - C++ signature: `int GET_ENTITY_MAX_HEALTH(Entity p0, BOOL p1)`
#[doc(alias = "GET_ENTITY_MAX_HEALTH")]
#[doc(alias = "GetEntityMaxHealth")]
#[inline]
pub fn get_entity_max_health(p0: Entity, p1: bool) -> i32 {
    invoke(0x92E8F3C3EA28A89F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_ENTITY_MODEL` — Native ID `0x6DEF2C9A2589560C` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityModel`
/// - C++ signature: `Hash GET_ENTITY_MODEL(Entity p0)`
#[doc(alias = "GET_ENTITY_MODEL")]
#[doc(alias = "GetEntityModel")]
#[inline]
pub fn get_entity_model(p0: Entity) -> Hash {
    invoke(0x6DEF2C9A2589560C, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_POPULATION_TYPE` — Native ID `0x492847A4521D779D` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityPopulationType`
/// - C++ signature: `Hash GET_ENTITY_POPULATION_TYPE(Entity p0)`
#[doc(alias = "GET_ENTITY_POPULATION_TYPE")]
#[doc(alias = "GetEntityPopulationType")]
#[inline]
pub fn get_entity_population_type(p0: Entity) -> Hash {
    invoke(0x492847A4521D779D, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_PROOFS` — Native ID `0x05EF7715930F2528` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityProofs`
/// - C++ signature: `Hash GET_ENTITY_PROOFS(Entity p0)`
#[doc(alias = "GET_ENTITY_PROOFS")]
#[doc(alias = "GetEntityProofs")]
#[inline]
pub fn get_entity_proofs(p0: Entity) -> Hash {
    invoke(0x05EF7715930F2528, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_QUATERNION` — Native ID `0x2EDAE1E0ED4ED0A7` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetEntityQuaternion`
/// - C++ signature: `void GET_ENTITY_QUATERNION(Vector3 p0, Any p1, Any p2, Any p3, Any p4)`
#[doc(alias = "GET_ENTITY_QUATERNION")]
#[doc(alias = "GetEntityQuaternion")]
#[inline]
pub fn get_entity_quaternion(p0: Vector3, p1: Any, p2: Any, p3: Any, p4: Any) {
    invoke(0x2EDAE1E0ED4ED0A7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::GET_ENTITY_ROTATION` — Native ID `0x3CD34B701F635079` (`verified-medium`).
///
/// - FiveM Lua alias: `GetEntityRotation`
/// - C++ signature: `Vector3 GET_ENTITY_ROTATION(Entity p0, int p1)`
#[doc(alias = "GET_ENTITY_ROTATION")]
#[doc(alias = "GetEntityRotation")]
#[inline]
pub fn get_entity_rotation(p0: Entity, p1: i32) -> Vector3 {
    invoke(0x3CD34B701F635079, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_ENTITY_ROTATION_VELOCITY` — Native ID `0x9749C5EA51F1FB46` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetEntityRotationVelocity`
/// - C++ signature: `Vector3 GET_ENTITY_ROTATION_VELOCITY(Vector3 p0)`
#[doc(alias = "GET_ENTITY_ROTATION_VELOCITY")]
#[doc(alias = "GetEntityRotationVelocity")]
#[inline]
pub fn get_entity_rotation_velocity(p0: Vector3) -> Vector3 {
    invoke(0x9749C5EA51F1FB46, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_SCRIPT` — Native ID `0x5B4D4934A2E49B9E` (`inferred-high`).
///
/// - FiveM Lua alias: `GetEntityScript`
/// - C++ signature: `Hash GET_ENTITY_SCRIPT(Entity p0)`
#[doc(alias = "GET_ENTITY_SCRIPT")]
#[doc(alias = "GetEntityScript")]
#[inline]
pub fn get_entity_script(p0: Entity) -> Hash {
    invoke(0x5B4D4934A2E49B9E, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_SPEED` — Native ID `0x5ACC207E04945AEF` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntitySpeed`
/// - C++ signature: `float GET_ENTITY_SPEED(Entity p0)`
#[doc(alias = "GET_ENTITY_SPEED")]
#[doc(alias = "GetEntitySpeed")]
#[inline]
pub fn get_entity_speed(p0: Entity) -> f32 {
    invoke(0x5ACC207E04945AEF, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_SPEED_VECTOR` — Native ID `0x95BE623A0D24F67E` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntitySpeedVector`
/// - C++ signature: `Vector3 GET_ENTITY_SPEED_VECTOR(Vector3 p0, BOOL p1)`
#[doc(alias = "GET_ENTITY_SPEED_VECTOR")]
#[doc(alias = "GetEntitySpeedVector")]
#[inline]
pub fn get_entity_speed_vector(p0: Vector3, p1: bool) -> Vector3 {
    invoke(0x95BE623A0D24F67E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_ENTITY_SUBMERGED_LEVEL` — Native ID `0xC02617CEB5883C08` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntitySubmergedLevel`
/// - C++ signature: `float GET_ENTITY_SUBMERGED_LEVEL(Entity p0)`
#[doc(alias = "GET_ENTITY_SUBMERGED_LEVEL")]
#[doc(alias = "GetEntitySubmergedLevel")]
#[inline]
pub fn get_entity_submerged_level(p0: Entity) -> f32 {
    invoke(0xC02617CEB5883C08, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_TYPE` — Native ID `0x5B994B1F68096953` (`corroborated`).
///
/// - FiveM Lua alias: `GetEntityType`
/// - C++ signature: `Hash GET_ENTITY_TYPE(Entity p0)`
#[doc(alias = "GET_ENTITY_TYPE")]
#[doc(alias = "GetEntityType")]
#[inline]
pub fn get_entity_type(p0: Entity) -> Hash {
    invoke(0x5B994B1F68096953, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_ENTITY_UPRIGHT_VALUE` — Native ID `0xAE9F3C41A9C67419` (`verified-medium`).
///
/// - FiveM Lua alias: `GetEntityUprightValue`
/// - C++ signature: `float GET_ENTITY_UPRIGHT_VALUE(Entity p0)`
#[doc(alias = "GET_ENTITY_UPRIGHT_VALUE")]
#[doc(alias = "GetEntityUprightValue")]
#[inline]
pub fn get_entity_upright_value(p0: Entity) -> f32 {
    invoke(0xAE9F3C41A9C67419, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_IS_ANIMAL` — Native ID `0x0BAB99D665EFF0E3` (`corroborated`).
///
/// - FiveM Lua alias: `GetIsAnimal`
/// - C++ signature: `BOOL GET_IS_ANIMAL(Entity p0)`
#[doc(alias = "GET_IS_ANIMAL")]
#[doc(alias = "GetIsAnimal")]
#[inline]
pub fn get_is_animal(p0: Entity) -> bool {
    invoke(0x0BAB99D665EFF0E3, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::GET_MATCHING_ENTITIES` — Native ID `0xD6BD37C27B33065E` (`corroborated`).
///
/// - FiveM Lua alias: `GetMatchingEntities`
/// - C++ signature: `int GET_MATCHING_ENTITIES(int p0, int p1, int p2, int p3, Hash p4, Any p5)`
#[doc(alias = "GET_MATCHING_ENTITIES")]
#[doc(alias = "GetMatchingEntities")]
#[inline]
pub fn get_matching_entities(p0: i32, p1: i32, p2: i32, p3: i32, p4: Hash, p5: Any) -> i32 {
    invoke(0xD6BD37C27B33065E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::GET_OFFSET_FROM_ENTITY_GIVEN_WORLD_COORDS` — Native ID `0xD3651963B68394E5` (`verified-high`).
///
/// - FiveM Lua alias: `GetOffsetFromEntityGivenWorldCoords`
/// - C++ signature: `Vector3 GET_OFFSET_FROM_ENTITY_GIVEN_WORLD_COORDS(Entity p0, Vector3 p1)`
#[doc(alias = "GET_OFFSET_FROM_ENTITY_GIVEN_WORLD_COORDS")]
#[doc(alias = "GetOffsetFromEntityGivenWorldCoords")]
#[inline]
pub fn get_offset_from_entity_given_world_coords(p0: Entity, p1: Vector3) -> Vector3 {
    invoke(0xD3651963B68394E5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS` — Native ID `0x4F1ED7B7E7660CD7` (`verified-high`).
///
/// - FiveM Lua alias: `GetOffsetFromEntityInWorldCoords`
/// - C++ signature: `Vector3 GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(Entity p0, Vector3 p1)`
#[doc(alias = "GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS")]
#[doc(alias = "GetOffsetFromEntityInWorldCoords")]
#[inline]
pub fn get_offset_from_entity_in_world_coords(p0: Entity, p1: Vector3) -> Vector3 {
    invoke(0x4F1ED7B7E7660CD7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::GET_WORLD_POSITION_OF_ENTITY_BONE` — Native ID `0xCB97E35A7D305AF1` (`corroborated`).
///
/// - FiveM Lua alias: `GetWorldPositionOfEntityBone`
/// - C++ signature: `Vector3 GET_WORLD_POSITION_OF_ENTITY_BONE(Entity p0, int p1)`
#[doc(alias = "GET_WORLD_POSITION_OF_ENTITY_BONE")]
#[doc(alias = "GetWorldPositionOfEntityBone")]
#[inline]
pub fn get_world_position_of_entity_bone(p0: Entity, p1: i32) -> Vector3 {
    invoke(0xCB97E35A7D305AF1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::HAS_ANIM_EVENT_FIRED` — Native ID `0xBFA0B5F8A7AE33B7` (`corroborated`).
///
/// - FiveM Lua alias: `HasAnimEventFired`
/// - C++ signature: `BOOL HAS_ANIM_EVENT_FIRED(Entity p0, Hash p1)`
#[doc(alias = "HAS_ANIM_EVENT_FIRED")]
#[doc(alias = "HasAnimEventFired")]
#[inline]
pub fn has_anim_event_fired(p0: Entity, p1: Hash) -> bool {
    invoke(0xBFA0B5F8A7AE33B7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::HAS_COLLISION_LOADED_AROUND_ENTITY` — Native ID `0xAD4630A3414E9FF6` (`corroborated`).
///
/// - FiveM Lua alias: `HasCollisionLoadedAroundEntity`
/// - C++ signature: `BOOL HAS_COLLISION_LOADED_AROUND_ENTITY(Entity p0)`
#[doc(alias = "HAS_COLLISION_LOADED_AROUND_ENTITY")]
#[doc(alias = "HasCollisionLoadedAroundEntity")]
#[inline]
pub fn has_collision_loaded_around_entity(p0: Entity) -> bool {
    invoke(0xAD4630A3414E9FF6, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::HAS_COLLISION_LOADED_AROUND_POSITION` — Native ID `0xEC63BA54940423B9` (`corroborated`).
///
/// - FiveM Lua alias: `HasCollisionLoadedAroundPosition`
/// - C++ signature: `BOOL HAS_COLLISION_LOADED_AROUND_POSITION(Vector3 p0)`
#[doc(alias = "HAS_COLLISION_LOADED_AROUND_POSITION")]
#[doc(alias = "HasCollisionLoadedAroundPosition")]
#[inline]
pub fn has_collision_loaded_around_position(p0: Vector3) -> bool {
    invoke(0xEC63BA54940423B9, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::HAS_ENTITY_BEEN_DAMAGED_BY_ANY_OBJECT` — Native ID `0x7F32DC598C4489C7` (`corroborated`).
///
/// - FiveM Lua alias: `HasEntityBeenDamagedByAnyObject`
/// - C++ signature: `BOOL HAS_ENTITY_BEEN_DAMAGED_BY_ANY_OBJECT(Entity p0)`
#[doc(alias = "HAS_ENTITY_BEEN_DAMAGED_BY_ANY_OBJECT")]
#[doc(alias = "HasEntityBeenDamagedByAnyObject")]
#[inline]
pub fn has_entity_been_damaged_by_any_object(p0: Entity) -> bool {
    invoke(0x7F32DC598C4489C7, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::HAS_ENTITY_BEEN_DAMAGED_BY_ANY_PED` — Native ID `0xD2AD278166CB163B` (`corroborated`).
///
/// - FiveM Lua alias: `HasEntityBeenDamagedByAnyPed`
/// - C++ signature: `BOOL HAS_ENTITY_BEEN_DAMAGED_BY_ANY_PED(Entity p0)`
#[doc(alias = "HAS_ENTITY_BEEN_DAMAGED_BY_ANY_PED")]
#[doc(alias = "HasEntityBeenDamagedByAnyPed")]
#[inline]
pub fn has_entity_been_damaged_by_any_ped(p0: Entity) -> bool {
    invoke(0xD2AD278166CB163B, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::HAS_ENTITY_BEEN_DAMAGED_BY_ANY_VEHICLE` — Native ID `0x219A3BDC96A283D9` (`corroborated`).
///
/// - FiveM Lua alias: `HasEntityBeenDamagedByAnyVehicle`
/// - C++ signature: `BOOL HAS_ENTITY_BEEN_DAMAGED_BY_ANY_VEHICLE(Entity p0)`
#[doc(alias = "HAS_ENTITY_BEEN_DAMAGED_BY_ANY_VEHICLE")]
#[doc(alias = "HasEntityBeenDamagedByAnyVehicle")]
#[inline]
pub fn has_entity_been_damaged_by_any_vehicle(p0: Entity) -> bool {
    invoke(0x219A3BDC96A283D9, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::HAS_ENTITY_BEEN_DAMAGED_BY_ENTITY` — Native ID `0xEEBC537984918413` (`corroborated`).
///
/// - FiveM Lua alias: `HasEntityBeenDamagedByEntity`
/// - C++ signature: `BOOL HAS_ENTITY_BEEN_DAMAGED_BY_ENTITY(Entity p0, Entity p1, BOOL p2, BOOL p3)`
#[doc(alias = "HAS_ENTITY_BEEN_DAMAGED_BY_ENTITY")]
#[doc(alias = "HasEntityBeenDamagedByEntity")]
#[inline]
pub fn has_entity_been_damaged_by_entity(p0: Entity, p1: Entity, p2: bool, p3: bool) -> bool {
    invoke(0xEEBC537984918413, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::HAS_ENTITY_CLEAR_LOS_TO_COORD` — Native ID `0x394591B3F36240B7` (`corroborated`).
///
/// - FiveM Lua alias: `HasEntityClearLosToCoord`
/// - C++ signature: `BOOL HAS_ENTITY_CLEAR_LOS_TO_COORD(Entity p0, Vector3 p1, BOOL p2, BOOL p3)`
#[doc(alias = "HAS_ENTITY_CLEAR_LOS_TO_COORD")]
#[doc(alias = "HasEntityClearLosToCoord")]
#[inline]
pub fn has_entity_clear_los_to_coord(p0: Entity, p1: Vector3, p2: bool, p3: bool) -> bool {
    invoke(0x394591B3F36240B7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::HAS_ENTITY_CLEAR_LOS_TO_ENTITY` — Native ID `0xD2DC5E5303200848` (`corroborated`).
///
/// - FiveM Lua alias: `HasEntityClearLosToEntity`
/// - C++ signature: `BOOL HAS_ENTITY_CLEAR_LOS_TO_ENTITY(Entity p0, Entity p1, BOOL p2, BOOL p3)`
#[doc(alias = "HAS_ENTITY_CLEAR_LOS_TO_ENTITY")]
#[doc(alias = "HasEntityClearLosToEntity")]
#[inline]
pub fn has_entity_clear_los_to_entity(p0: Entity, p1: Entity, p2: bool, p3: bool) -> bool {
    invoke(0xD2DC5E5303200848, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::HAS_ENTITY_COLLIDED_WITH_ANYTHING` — Native ID `0x38B06F0020E78AE1` (`corroborated`).
///
/// - FiveM Lua alias: `HasEntityCollidedWithAnything`
/// - C++ signature: `BOOL HAS_ENTITY_COLLIDED_WITH_ANYTHING(Entity p0)`
#[doc(alias = "HAS_ENTITY_COLLIDED_WITH_ANYTHING")]
#[doc(alias = "HasEntityCollidedWithAnything")]
#[inline]
pub fn has_entity_collided_with_anything(p0: Entity) -> bool {
    invoke(0x38B06F0020E78AE1, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_AN_OBJECT` — Native ID `0x5C8A0210F5D85AB9` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAnObject`
/// - C++ signature: `BOOL IS_ENTITY_AN_OBJECT(Entity p0)`
#[doc(alias = "IS_ENTITY_AN_OBJECT")]
#[doc(alias = "IsEntityAnObject")]
#[inline]
pub fn is_entity_an_object(p0: Entity) -> bool {
    invoke(0x5C8A0210F5D85AB9, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_ATTACHED` — Native ID `0x40A63F48119529C5` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAttached`
/// - C++ signature: `BOOL IS_ENTITY_ATTACHED(Entity p0)`
#[doc(alias = "IS_ENTITY_ATTACHED")]
#[doc(alias = "IsEntityAttached")]
#[inline]
pub fn is_entity_attached(p0: Entity) -> bool {
    invoke(0x40A63F48119529C5, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_ATTACHED_TO_ANY_OBJECT` — Native ID `0x870FE54CCF93E09E` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAttachedToAnyObject`
/// - C++ signature: `BOOL IS_ENTITY_ATTACHED_TO_ANY_OBJECT(Entity p0)`
#[doc(alias = "IS_ENTITY_ATTACHED_TO_ANY_OBJECT")]
#[doc(alias = "IsEntityAttachedToAnyObject")]
#[inline]
pub fn is_entity_attached_to_any_object(p0: Entity) -> bool {
    invoke(0x870FE54CCF93E09E, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_ATTACHED_TO_ANY_PED` — Native ID `0x12D3576537BEEAC2` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAttachedToAnyPed`
/// - C++ signature: `BOOL IS_ENTITY_ATTACHED_TO_ANY_PED(Entity p0)`
#[doc(alias = "IS_ENTITY_ATTACHED_TO_ANY_PED")]
#[doc(alias = "IsEntityAttachedToAnyPed")]
#[inline]
pub fn is_entity_attached_to_any_ped(p0: Entity) -> bool {
    invoke(0x12D3576537BEEAC2, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_ATTACHED_TO_ANY_VEHICLE` — Native ID `0xD18C98B6ED2091F2` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAttachedToAnyVehicle`
/// - C++ signature: `BOOL IS_ENTITY_ATTACHED_TO_ANY_VEHICLE(Entity p0)`
#[doc(alias = "IS_ENTITY_ATTACHED_TO_ANY_VEHICLE")]
#[doc(alias = "IsEntityAttachedToAnyVehicle")]
#[inline]
pub fn is_entity_attached_to_any_vehicle(p0: Entity) -> bool {
    invoke(0xD18C98B6ED2091F2, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_ATTACHED_TO_ENTITY` — Native ID `0x6B68FAC1EAB5C3AD` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAttachedToEntity`
/// - C++ signature: `BOOL IS_ENTITY_ATTACHED_TO_ENTITY(Entity p0, Entity p1)`
#[doc(alias = "IS_ENTITY_ATTACHED_TO_ENTITY")]
#[doc(alias = "IsEntityAttachedToEntity")]
#[inline]
pub fn is_entity_attached_to_entity(p0: Entity, p1: Entity) -> bool {
    invoke(0x6B68FAC1EAB5C3AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::IS_ENTITY_AT_COORD` — Native ID `0xFD16B8E7A1A7CBD9` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAtCoord`
/// - C++ signature: `BOOL IS_ENTITY_AT_COORD(Entity p0, Vector3 p1, Vector3 p2, BOOL p3, BOOL p4, int p5)`
#[doc(alias = "IS_ENTITY_AT_COORD")]
#[doc(alias = "IsEntityAtCoord")]
#[inline]
pub fn is_entity_at_coord(p0: Entity, p1: Vector3, p2: Vector3, p3: bool, p4: bool, p5: i32) -> bool {
    invoke(0xFD16B8E7A1A7CBD9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::IS_ENTITY_AT_ENTITY` — Native ID `0x7C85D8093FA80FD4` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAtEntity`
/// - C++ signature: `BOOL IS_ENTITY_AT_ENTITY(Entity p0, Entity p1, Vector3 p2, BOOL p3, BOOL p4, int p5)`
#[doc(alias = "IS_ENTITY_AT_ENTITY")]
#[doc(alias = "IsEntityAtEntity")]
#[inline]
pub fn is_entity_at_entity(p0: Entity, p1: Entity, p2: Vector3, p3: bool, p4: bool, p5: i32) -> bool {
    invoke(0x7C85D8093FA80FD4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::IS_ENTITY_A_MISSION_ENTITY` — Native ID `0xB24B442EEC7E6F09` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAMissionEntity`
/// - C++ signature: `BOOL IS_ENTITY_A_MISSION_ENTITY(Entity p0)`
#[doc(alias = "IS_ENTITY_A_MISSION_ENTITY")]
#[doc(alias = "IsEntityAMissionEntity")]
#[inline]
pub fn is_entity_a_mission_entity(p0: Entity) -> bool {
    invoke(0xB24B442EEC7E6F09, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_A_PED` — Native ID `0xD225B15A307E896E` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAPed`
/// - C++ signature: `BOOL IS_ENTITY_A_PED(Entity p0)`
#[doc(alias = "IS_ENTITY_A_PED")]
#[doc(alias = "IsEntityAPed")]
#[inline]
pub fn is_entity_a_ped(p0: Entity) -> bool {
    invoke(0xD225B15A307E896E, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_A_VEHICLE` — Native ID `0xA03313B33C26950B` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityAVehicle`
/// - C++ signature: `BOOL IS_ENTITY_A_VEHICLE(Entity p0)`
#[doc(alias = "IS_ENTITY_A_VEHICLE")]
#[doc(alias = "IsEntityAVehicle")]
#[inline]
pub fn is_entity_a_vehicle(p0: Entity) -> bool {
    invoke(0xA03313B33C26950B, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_DEAD` — Native ID `0x18AFB44582A4E077` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityDead`
/// - C++ signature: `BOOL IS_ENTITY_DEAD(Entity p0)`
#[doc(alias = "IS_ENTITY_DEAD")]
#[doc(alias = "IsEntityDead")]
#[inline]
pub fn is_entity_dead(p0: Entity) -> bool {
    invoke(0x18AFB44582A4E077, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_IN_AIR` — Native ID `0xB68DFF497791C813` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityInAir`
/// - C++ signature: `BOOL IS_ENTITY_IN_AIR(Entity p0)`
#[doc(alias = "IS_ENTITY_IN_AIR")]
#[doc(alias = "IsEntityInAir")]
#[inline]
pub fn is_entity_in_air(p0: Entity) -> bool {
    invoke(0xB68DFF497791C813, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_IN_AREA` — Native ID `0xF5E9E6C1F3D9CB3B` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityInArea`
/// - C++ signature: `BOOL IS_ENTITY_IN_AREA(Entity p0, Vector3 p1, Vector3 p2, BOOL p3, BOOL p4, int p5)`
#[doc(alias = "IS_ENTITY_IN_AREA")]
#[doc(alias = "IsEntityInArea")]
#[inline]
pub fn is_entity_in_area(p0: Entity, p1: Vector3, p2: Vector3, p3: bool, p4: bool, p5: i32) -> bool {
    invoke(0xF5E9E6C1F3D9CB3B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::IS_ENTITY_IN_WATER` — Native ID `0x53BB98DC221A3EDA` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityInWater`
/// - C++ signature: `BOOL IS_ENTITY_IN_WATER(Entity p0)`
#[doc(alias = "IS_ENTITY_IN_WATER")]
#[doc(alias = "IsEntityInWater")]
#[inline]
pub fn is_entity_in_water(p0: Entity) -> bool {
    invoke(0x53BB98DC221A3EDA, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_OCCLUDED` — Native ID `0x7B9BA9DBEBFE7717` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityOccluded`
/// - C++ signature: `BOOL IS_ENTITY_OCCLUDED(Entity p0)`
#[doc(alias = "IS_ENTITY_OCCLUDED")]
#[doc(alias = "IsEntityOccluded")]
#[inline]
pub fn is_entity_occluded(p0: Entity) -> bool {
    invoke(0x7B9BA9DBEBFE7717, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_ON_SCREEN` — Native ID `0x272487E09EC3EA2A` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityOnScreen`
/// - C++ signature: `BOOL IS_ENTITY_ON_SCREEN(Entity p0)`
#[doc(alias = "IS_ENTITY_ON_SCREEN")]
#[doc(alias = "IsEntityOnScreen")]
#[inline]
pub fn is_entity_on_screen(p0: Entity) -> bool {
    invoke(0x272487E09EC3EA2A, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_PLAYING_ANIM` — Native ID `0x593B6EB7211B62A3` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityPlayingAnim`
/// - C++ signature: `BOOL IS_ENTITY_PLAYING_ANIM(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "IS_ENTITY_PLAYING_ANIM")]
#[doc(alias = "IsEntityPlayingAnim")]
#[inline]
pub fn is_entity_playing_anim(p0: Entity, p1: i32, p2: i32, p3: i32) -> bool {
    invoke(0x593B6EB7211B62A3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::IS_ENTITY_STATIC` — Native ID `0x5F09479E79B97520` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityStatic`
/// - C++ signature: `BOOL IS_ENTITY_STATIC(Entity p0)`
#[doc(alias = "IS_ENTITY_STATIC")]
#[doc(alias = "IsEntityStatic")]
#[inline]
pub fn is_entity_static(p0: Entity) -> bool {
    invoke(0x5F09479E79B97520, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_TOUCHING_ENTITY` — Native ID `0xB3C37BDC65DCFB59` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityTouchingEntity`
/// - C++ signature: `BOOL IS_ENTITY_TOUCHING_ENTITY(Entity p0, Entity p1)`
#[doc(alias = "IS_ENTITY_TOUCHING_ENTITY")]
#[doc(alias = "IsEntityTouchingEntity")]
#[inline]
pub fn is_entity_touching_entity(p0: Entity, p1: Entity) -> bool {
    invoke(0xB3C37BDC65DCFB59, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::IS_ENTITY_TOUCHING_MODEL` — Native ID `0x21468974D51C1437` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityTouchingModel`
/// - C++ signature: `BOOL IS_ENTITY_TOUCHING_MODEL(Entity p0, Hash p1)`
#[doc(alias = "IS_ENTITY_TOUCHING_MODEL")]
#[doc(alias = "IsEntityTouchingModel")]
#[inline]
pub fn is_entity_touching_model(p0: Entity, p1: Hash) -> bool {
    invoke(0x21468974D51C1437, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::IS_ENTITY_UPRIGHT` — Native ID `0x2B04D9A709095027` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityUpright`
/// - C++ signature: `BOOL IS_ENTITY_UPRIGHT(Entity p0, float p1)`
#[doc(alias = "IS_ENTITY_UPRIGHT")]
#[doc(alias = "IsEntityUpright")]
#[inline]
pub fn is_entity_upright(p0: Entity, p1: f32) -> bool {
    invoke(0x2B04D9A709095027, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::IS_ENTITY_UPSIDEDOWN` — Native ID `0xBE5526B5EF621C25` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityUpsidedown`
/// - C++ signature: `BOOL IS_ENTITY_UPSIDEDOWN(Entity p0)`
#[doc(alias = "IS_ENTITY_UPSIDEDOWN")]
#[doc(alias = "IsEntityUpsidedown")]
#[inline]
pub fn is_entity_upsidedown(p0: Entity) -> bool {
    invoke(0xBE5526B5EF621C25, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_VISIBLE` — Native ID `0x805BFB3500369134` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityVisible`
/// - C++ signature: `BOOL IS_ENTITY_VISIBLE(Entity p0)`
#[doc(alias = "IS_ENTITY_VISIBLE")]
#[doc(alias = "IsEntityVisible")]
#[inline]
pub fn is_entity_visible(p0: Entity) -> bool {
    invoke(0x805BFB3500369134, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT` — Native ID `0x1880CDE50DEC38DB` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityVisibleToScript`
/// - C++ signature: `BOOL IS_ENTITY_VISIBLE_TO_SCRIPT(Entity p0)`
#[doc(alias = "IS_ENTITY_VISIBLE_TO_SCRIPT")]
#[doc(alias = "IsEntityVisibleToScript")]
#[inline]
pub fn is_entity_visible_to_script(p0: Entity) -> bool {
    invoke(0x1880CDE50DEC38DB, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_ENTITY_WAITING_FOR_WORLD_COLLISION` — Native ID `0x23CEEE22A1E33D17` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityWaitingForWorldCollision`
/// - C++ signature: `BOOL IS_ENTITY_WAITING_FOR_WORLD_COLLISION(Entity p0)`
#[doc(alias = "IS_ENTITY_WAITING_FOR_WORLD_COLLISION")]
#[doc(alias = "IsEntityWaitingForWorldCollision")]
#[inline]
pub fn is_entity_waiting_for_world_collision(p0: Entity) -> bool {
    invoke(0x23CEEE22A1E33D17, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::IS_MAP_ENTITY_PINNED` — Native ID `0x6AB078F6E00BBE28` (`corroborated`).
///
/// - FiveM Lua alias: `IsMapEntityPinned`
/// - C++ signature: `BOOL IS_MAP_ENTITY_PINNED(int p0)`
#[doc(alias = "IS_MAP_ENTITY_PINNED")]
#[doc(alias = "IsMapEntityPinned")]
#[inline]
pub fn is_map_entity_pinned(p0: i32) -> bool {
    invoke(0x6AB078F6E00BBE28, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::PIN_CLOSEST_MAP_ENTITY` — Native ID `0x75B661AD90CF97DA` (`corroborated`).
///
/// - FiveM Lua alias: `PinClosestMapEntity`
/// - C++ signature: `int PIN_CLOSEST_MAP_ENTITY(Hash p0, Vector3 p1, int p2)`
#[doc(alias = "PIN_CLOSEST_MAP_ENTITY")]
#[doc(alias = "PinClosestMapEntity")]
#[inline]
pub fn pin_closest_map_entity(p0: Hash, p1: Vector3, p2: i32) -> i32 {
    invoke(0x75B661AD90CF97DA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::PLACE_ENTITY_ON_GROUND_PROPERLY` — Native ID `0x6188D2D66A786EC4` (`corroborated`).
///
/// - FiveM Lua alias: `PlaceEntityOnGroundProperly`
/// - C++ signature: `BOOL PLACE_ENTITY_ON_GROUND_PROPERLY(Entity p0, BOOL p1)`
#[doc(alias = "PLACE_ENTITY_ON_GROUND_PROPERLY")]
#[doc(alias = "PlaceEntityOnGroundProperly")]
#[inline]
pub fn place_entity_on_ground_properly(p0: Entity, p1: bool) -> bool {
    invoke(0x6188D2D66A786EC4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::REMOVE_MODEL_HIDE` — Native ID `0x8909DEC5C0C7567A` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveModelHide`
/// - C++ signature: `void REMOVE_MODEL_HIDE(Vector3 p0, float p1, Hash p2, BOOL p3)`
#[doc(alias = "REMOVE_MODEL_HIDE")]
#[doc(alias = "RemoveModelHide")]
#[inline]
pub fn remove_model_hide(p0: Vector3, p1: f32, p2: Hash, p3: bool) {
    invoke(0x8909DEC5C0C7567A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::REMOVE_MODEL_SWAP` — Native ID `0x5EB347E87DB1E3D9` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveModelSwap`
/// - C++ signature: `void REMOVE_MODEL_SWAP(Vector3 p0, float p1, Hash p2, Hash p3, BOOL p4)`
#[doc(alias = "REMOVE_MODEL_SWAP")]
#[doc(alias = "RemoveModelSwap")]
#[inline]
pub fn remove_model_swap(p0: Vector3, p1: f32, p2: Hash, p3: Hash, p4: bool) {
    invoke(0x5EB347E87DB1E3D9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::RESET_ENTITY_ALPHA` — Native ID `0xB88626548BB4610B` (`corroborated`).
///
/// - FiveM Lua alias: `ResetEntityAlpha`
/// - C++ signature: `void RESET_ENTITY_ALPHA(Entity p0)`
#[doc(alias = "RESET_ENTITY_ALPHA")]
#[doc(alias = "ResetEntityAlpha")]
#[inline]
pub fn reset_entity_alpha(p0: Entity) {
    invoke(0xB88626548BB4610B, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::SCRIPT_OVERRIDE_ENTITY_LOOT_TABLE_PERMANENT` — Native ID `0xA1F17A1773FC3294` (`corroborated`).
///
/// - FiveM Lua alias: `ScriptOverrideEntityLootTablePermanent`
/// - C++ signature: `BOOL SCRIPT_OVERRIDE_ENTITY_LOOT_TABLE_PERMANENT(Entity p0, Hash p1)`
#[doc(alias = "SCRIPT_OVERRIDE_ENTITY_LOOT_TABLE_PERMANENT")]
#[doc(alias = "ScriptOverrideEntityLootTablePermanent")]
#[inline]
pub fn script_override_entity_loot_table_permanent(p0: Entity, p1: Hash) -> bool {
    invoke(0xA1F17A1773FC3294, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_CAN_AUTO_VAULT_ON_ENTITY` — Native ID `0x057706287F9B98BB` (`corroborated`).
///
/// - FiveM Lua alias: `SetCanAutoVaultOnEntity`
/// - C++ signature: `void SET_CAN_AUTO_VAULT_ON_ENTITY(Entity p0, BOOL p1)`
#[doc(alias = "SET_CAN_AUTO_VAULT_ON_ENTITY")]
#[doc(alias = "SetCanAutoVaultOnEntity")]
#[inline]
pub fn set_can_auto_vault_on_entity(p0: Entity, p1: bool) {
    invoke(0x057706287F9B98BB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_CAN_CLIMB_ON_ENTITY` — Native ID `0xF706C3B3DB512D59` (`corroborated`).
///
/// - FiveM Lua alias: `SetCanClimbOnEntity`
/// - C++ signature: `void SET_CAN_CLIMB_ON_ENTITY(Entity p0, BOOL p1)`
#[doc(alias = "SET_CAN_CLIMB_ON_ENTITY")]
#[doc(alias = "SetCanClimbOnEntity")]
#[inline]
pub fn set_can_climb_on_entity(p0: Entity, p1: bool) {
    invoke(0xF706C3B3DB512D59, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_ALPHA` — Native ID `0xE2618458F20896D4` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityAlpha`
/// - C++ signature: `void SET_ENTITY_ALPHA(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_ENTITY_ALPHA")]
#[doc(alias = "SetEntityAlpha")]
#[inline]
pub fn set_entity_alpha(p0: Entity, p1: i32, p2: bool) {
    invoke(0xE2618458F20896D4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::SET_ENTITY_ANGULAR_VELOCITY` — Native ID `0x6C024422F1CAC1EA` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetEntityAngularVelocity`
/// - C++ signature: `void SET_ENTITY_ANGULAR_VELOCITY(Entity p0, Vector3 p1)`
#[doc(alias = "SET_ENTITY_ANGULAR_VELOCITY")]
#[doc(alias = "SetEntityAngularVelocity")]
#[inline]
pub fn set_entity_angular_velocity(p0: Entity, p1: Vector3) {
    invoke(0x6C024422F1CAC1EA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_AS_MISSION_ENTITY` — Native ID `0xF7D1A79123E63D77` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityAsMissionEntity`
/// - C++ signature: `void SET_ENTITY_AS_MISSION_ENTITY(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_ENTITY_AS_MISSION_ENTITY")]
#[doc(alias = "SetEntityAsMissionEntity")]
#[inline]
pub fn set_entity_as_mission_entity(p0: Entity, p1: bool, p2: bool) {
    invoke(0xF7D1A79123E63D77, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::SET_ENTITY_AS_NO_LONGER_NEEDED` — Native ID `0xE9D4698BB68E2D07` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityAsNoLongerNeeded`
/// - C++ signature: `void SET_ENTITY_AS_NO_LONGER_NEEDED(Any p0)`
#[doc(alias = "SET_ENTITY_AS_NO_LONGER_NEEDED")]
#[doc(alias = "SetEntityAsNoLongerNeeded")]
#[inline]
pub fn set_entity_as_no_longer_needed(p0: Any) {
    invoke(0xE9D4698BB68E2D07, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::SET_ENTITY_CAN_BE_DAMAGED` — Native ID `0x46F179E0F2F92ADD` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityCanBeDamaged`
/// - C++ signature: `void SET_ENTITY_CAN_BE_DAMAGED(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_CAN_BE_DAMAGED")]
#[doc(alias = "SetEntityCanBeDamaged")]
#[inline]
pub fn set_entity_can_be_damaged(p0: Entity, p1: bool) {
    invoke(0x46F179E0F2F92ADD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_CAN_BE_DAMAGED_BY_RELATIONSHIP_GROUP` — Native ID `0x79B61FEAF10E504E` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityCanBeDamagedByRelationshipGroup`
/// - C++ signature: `void SET_ENTITY_CAN_BE_DAMAGED_BY_RELATIONSHIP_GROUP(Entity p0, BOOL p1, Hash p2)`
#[doc(alias = "SET_ENTITY_CAN_BE_DAMAGED_BY_RELATIONSHIP_GROUP")]
#[doc(alias = "SetEntityCanBeDamagedByRelationshipGroup")]
#[inline]
pub fn set_entity_can_be_damaged_by_relationship_group(p0: Entity, p1: bool, p2: Hash) {
    invoke(0x79B61FEAF10E504E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::SET_ENTITY_CAN_BE_TARGETED_WITHOUT_LOS` — Native ID `0xD7B2F04892F60CD1` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityCanBeTargetedWithoutLos`
/// - C++ signature: `void SET_ENTITY_CAN_BE_TARGETED_WITHOUT_LOS(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_CAN_BE_TARGETED_WITHOUT_LOS")]
#[doc(alias = "SetEntityCanBeTargetedWithoutLos")]
#[inline]
pub fn set_entity_can_be_targeted_without_los(p0: Entity, p1: bool) {
    invoke(0xD7B2F04892F60CD1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_CAN_ONLY_BE_DAMAGED_BY_SCRIPT_PARTICIPANTS` — Native ID `0xBEA94C66007C50AC` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetEntityCanOnlyBeDamagedByScriptParticipants`
/// - C++ signature: `void SET_ENTITY_CAN_ONLY_BE_DAMAGED_BY_SCRIPT_PARTICIPANTS(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_CAN_ONLY_BE_DAMAGED_BY_SCRIPT_PARTICIPANTS")]
#[doc(alias = "SetEntityCanOnlyBeDamagedByScriptParticipants")]
#[inline]
pub fn set_entity_can_only_be_damaged_by_script_participants(p0: Entity, p1: bool) {
    invoke(0xBEA94C66007C50AC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_COLLISION` — Native ID `0xF6BAC47309907DF6` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityCollision`
/// - C++ signature: `void SET_ENTITY_COLLISION(Entity p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "SET_ENTITY_COLLISION")]
#[doc(alias = "SetEntityCollision")]
#[inline]
pub fn set_entity_collision(p0: Entity, p1: bool, p2: bool, p3: bool) {
    invoke(0xF6BAC47309907DF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::SET_ENTITY_COMPLETELY_DISABLE_COLLISION` — Native ID `0xB7EC78A51FA7F137` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityCompletelyDisableCollision`
/// - C++ signature: `void SET_ENTITY_COMPLETELY_DISABLE_COLLISION(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_ENTITY_COMPLETELY_DISABLE_COLLISION")]
#[doc(alias = "SetEntityCompletelyDisableCollision")]
#[inline]
pub fn set_entity_completely_disable_collision(p0: Entity, p1: bool, p2: bool) {
    invoke(0xB7EC78A51FA7F137, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::SET_ENTITY_COORDS` — Native ID `0xF9F5FD94F97BC258` (`verified-medium`).
///
/// - FiveM Lua alias: `SetEntityCoords`
/// - C++ signature: `void SET_ENTITY_COORDS(Entity p0, Vector3 p1, BOOL p2, BOOL p3, BOOL p4, BOOL p5, float p6)`
#[doc(alias = "SET_ENTITY_COORDS")]
#[doc(alias = "SetEntityCoords")]
#[inline]
pub fn set_entity_coords(p0: Entity, p1: Vector3, p2: bool, p3: bool, p4: bool, p5: bool, p6: f32) {
    invoke(0xF9F5FD94F97BC258, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `ENTITY::SET_ENTITY_COORDS_NO_OFFSET` — Native ID `0x53E25C7ADC65CCAE` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityCoordsNoOffset`
/// - C++ signature: `void SET_ENTITY_COORDS_NO_OFFSET(Entity p0, Vector3 p1, BOOL p2, BOOL p3, BOOL p4, float p5)`
#[doc(alias = "SET_ENTITY_COORDS_NO_OFFSET")]
#[doc(alias = "SetEntityCoordsNoOffset")]
#[inline]
pub fn set_entity_coords_no_offset(p0: Entity, p1: Vector3, p2: bool, p3: bool, p4: bool, p5: f32) {
    invoke(0x53E25C7ADC65CCAE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::SET_ENTITY_DYNAMIC` — Native ID `0x09931CBB0403BB8C` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityDynamic`
/// - C++ signature: `void SET_ENTITY_DYNAMIC(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_DYNAMIC")]
#[doc(alias = "SetEntityDynamic")]
#[inline]
pub fn set_entity_dynamic(p0: Entity, p1: bool) {
    invoke(0x09931CBB0403BB8C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_HAS_GRAVITY` — Native ID `0x5EF7C058F31248D7` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityHasGravity`
/// - C++ signature: `void SET_ENTITY_HAS_GRAVITY(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_HAS_GRAVITY")]
#[doc(alias = "SetEntityHasGravity")]
#[inline]
pub fn set_entity_has_gravity(p0: Entity, p1: bool) {
    invoke(0x5EF7C058F31248D7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_HEADING` — Native ID `0xBA3B9AE430D463F9` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityHeading`
/// - C++ signature: `void SET_ENTITY_HEADING(Entity p0, float p1)`
#[doc(alias = "SET_ENTITY_HEADING")]
#[doc(alias = "SetEntityHeading")]
#[inline]
pub fn set_entity_heading(p0: Entity, p1: f32) {
    invoke(0xBA3B9AE430D463F9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_HEALTH` — Native ID `0x742054EA53D89812` (`verified-medium`).
///
/// - FiveM Lua alias: `SetEntityHealth`
/// - C++ signature: `void SET_ENTITY_HEALTH(Entity p0, int p1, Entity p2, BOOL p3, BOOL p4)`
#[doc(alias = "SET_ENTITY_HEALTH")]
#[doc(alias = "SetEntityHealth")]
#[inline]
pub fn set_entity_health(p0: Entity, p1: i32, p2: Entity, p3: bool, p4: bool) {
    invoke(0x742054EA53D89812, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::SET_ENTITY_INVINCIBLE` — Native ID `0x3BD903475A3C78C9` (`verified-medium`).
///
/// - FiveM Lua alias: `SetEntityInvincible`
/// - C++ signature: `void SET_ENTITY_INVINCIBLE(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_INVINCIBLE")]
#[doc(alias = "SetEntityInvincible")]
#[inline]
pub fn set_entity_invincible(p0: Entity, p1: bool) {
    invoke(0x3BD903475A3C78C9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_IS_TARGET_PRIORITY` — Native ID `0xBB34DE76F5A2E8F3` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityIsTargetPriority`
/// - C++ signature: `void SET_ENTITY_IS_TARGET_PRIORITY(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_IS_TARGET_PRIORITY")]
#[doc(alias = "SetEntityIsTargetPriority")]
#[inline]
pub fn set_entity_is_target_priority(p0: Entity, p1: bool) {
    invoke(0xBB34DE76F5A2E8F3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_LIGHTS` — Native ID `0x470123D0D1D2BAAB` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetEntityLights`
/// - C++ signature: `void SET_ENTITY_LIGHTS(Entity p0)`
#[doc(alias = "SET_ENTITY_LIGHTS")]
#[doc(alias = "SetEntityLights")]
#[inline]
pub fn set_entity_lights(p0: Entity) {
    invoke(0x470123D0D1D2BAAB, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::SET_ENTITY_LOAD_COLLISION_FLAG` — Native ID `0x12B7F8D164611CE5` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityLoadCollisionFlag`
/// - C++ signature: `void SET_ENTITY_LOAD_COLLISION_FLAG(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_LOAD_COLLISION_FLAG")]
#[doc(alias = "SetEntityLoadCollisionFlag")]
#[inline]
pub fn set_entity_load_collision_flag(p0: Entity, p1: bool) {
    invoke(0x12B7F8D164611CE5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_LOD_DIST` — Native ID `0x58378840A04BF80F` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityLodDist`
/// - C++ signature: `void SET_ENTITY_LOD_DIST(Entity p0, int p1)`
#[doc(alias = "SET_ENTITY_LOD_DIST")]
#[doc(alias = "SetEntityLodDist")]
#[inline]
pub fn set_entity_lod_dist(p0: Entity, p1: i32) {
    invoke(0x58378840A04BF80F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_MAX_HEALTH` — Native ID `0x7A68274AE9918309` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityMaxHealth`
/// - C++ signature: `void SET_ENTITY_MAX_HEALTH(Entity p0, int p1)`
#[doc(alias = "SET_ENTITY_MAX_HEALTH")]
#[doc(alias = "SetEntityMaxHealth")]
#[inline]
pub fn set_entity_max_health(p0: Entity, p1: i32) {
    invoke(0x7A68274AE9918309, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_MAX_SPEED` — Native ID `0x92685101D5F8B3BF` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetEntityMaxSpeed`
/// - C++ signature: `void SET_ENTITY_MAX_SPEED(Entity p0, float p1)`
#[doc(alias = "SET_ENTITY_MAX_SPEED")]
#[doc(alias = "SetEntityMaxSpeed")]
#[inline]
pub fn set_entity_max_speed(p0: Entity, p1: f32) {
    invoke(0x92685101D5F8B3BF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_NOWEAPONDECALS` — Native ID `0x7C4165E239B1A688` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityNoweapondecals`
/// - C++ signature: `void SET_ENTITY_NOWEAPONDECALS(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_NOWEAPONDECALS")]
#[doc(alias = "SetEntityNoweapondecals")]
#[inline]
pub fn set_entity_noweapondecals(p0: Entity, p1: bool) {
    invoke(0x7C4165E239B1A688, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_NO_COLLISION_ENTITY` — Native ID `0x7DDC3C721FC840F9` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityNoCollisionEntity`
/// - C++ signature: `void SET_ENTITY_NO_COLLISION_ENTITY(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "SET_ENTITY_NO_COLLISION_ENTITY")]
#[doc(alias = "SetEntityNoCollisionEntity")]
#[inline]
pub fn set_entity_no_collision_entity(p0: Entity, p1: Entity, p2: bool) {
    invoke(0x7DDC3C721FC840F9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::SET_ENTITY_ONLY_DAMAGED_BY_PLAYER` — Native ID `0xCF6A2BCFB8CA6797` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityOnlyDamagedByPlayer`
/// - C++ signature: `void SET_ENTITY_ONLY_DAMAGED_BY_PLAYER(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_ONLY_DAMAGED_BY_PLAYER")]
#[doc(alias = "SetEntityOnlyDamagedByPlayer")]
#[inline]
pub fn set_entity_only_damaged_by_player(p0: Entity, p1: bool) {
    invoke(0xCF6A2BCFB8CA6797, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_ONLY_DAMAGED_BY_RELATIONSHIP_GROUP` — Native ID `0x0F522EFB93E0955D` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityOnlyDamagedByRelationshipGroup`
/// - C++ signature: `void SET_ENTITY_ONLY_DAMAGED_BY_RELATIONSHIP_GROUP(Entity p0, BOOL p1, Hash p2)`
#[doc(alias = "SET_ENTITY_ONLY_DAMAGED_BY_RELATIONSHIP_GROUP")]
#[doc(alias = "SetEntityOnlyDamagedByRelationshipGroup")]
#[inline]
pub fn set_entity_only_damaged_by_relationship_group(p0: Entity, p1: bool, p2: Hash) {
    invoke(0x0F522EFB93E0955D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::SET_ENTITY_PROOFS` — Native ID `0x9076F4470511F663` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityProofs`
/// - C++ signature: `void SET_ENTITY_PROOFS(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_ENTITY_PROOFS")]
#[doc(alias = "SetEntityProofs")]
#[inline]
pub fn set_entity_proofs(p0: Entity, p1: i32, p2: bool) {
    invoke(0x9076F4470511F663, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::SET_ENTITY_ROTATION` — Native ID `0x0121BBE16337CEB2` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityRotation`
/// - C++ signature: `void SET_ENTITY_ROTATION(Entity p0, Vector3 p1, int p2, BOOL p3)`
#[doc(alias = "SET_ENTITY_ROTATION")]
#[doc(alias = "SetEntityRotation")]
#[inline]
pub fn set_entity_rotation(p0: Entity, p1: Vector3, p2: i32, p3: bool) {
    invoke(0x0121BBE16337CEB2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::SET_ENTITY_SHOULD_FREEZE_WAITING_ON_COLLISION` — Native ID `0x09FD360B8BF34B0C` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityShouldFreezeWaitingOnCollision`
/// - C++ signature: `void SET_ENTITY_SHOULD_FREEZE_WAITING_ON_COLLISION(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_SHOULD_FREEZE_WAITING_ON_COLLISION")]
#[doc(alias = "SetEntityShouldFreezeWaitingOnCollision")]
#[inline]
pub fn set_entity_should_freeze_waiting_on_collision(p0: Entity, p1: bool) {
    invoke(0x09FD360B8BF34B0C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_TRAFFICLIGHT_OVERRIDE` — Native ID `0xB47B9FED1E77D95E` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetEntityTrafficlightOverride`
/// - C++ signature: `void SET_ENTITY_TRAFFICLIGHT_OVERRIDE(Entity p0, int p1)`
#[doc(alias = "SET_ENTITY_TRAFFICLIGHT_OVERRIDE")]
#[doc(alias = "SetEntityTrafficlightOverride")]
#[inline]
pub fn set_entity_trafficlight_override(p0: Entity, p1: i32) {
    invoke(0xB47B9FED1E77D95E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_VELOCITY` — Native ID `0x91692E90E3664484` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityVelocity`
/// - C++ signature: `void SET_ENTITY_VELOCITY(Entity p0, Vector3 p1)`
#[doc(alias = "SET_ENTITY_VELOCITY")]
#[doc(alias = "SetEntityVelocity")]
#[inline]
pub fn set_entity_velocity(p0: Entity, p1: Vector3) {
    invoke(0x91692E90E3664484, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_ENTITY_VISIBLE` — Native ID `0x37B27ED0E86B4B03` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityVisible`
/// - C++ signature: `void SET_ENTITY_VISIBLE(Entity p0, BOOL p1)`
#[doc(alias = "SET_ENTITY_VISIBLE")]
#[doc(alias = "SetEntityVisible")]
#[inline]
pub fn set_entity_visible(p0: Entity, p1: bool) {
    invoke(0x37B27ED0E86B4B03, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::SET_OBJECT_AS_NO_LONGER_NEEDED` — Native ID `0xA45A5C19C51DD214` (`corroborated`).
///
/// - FiveM Lua alias: `SetObjectAsNoLongerNeeded`
/// - C++ signature: `void SET_OBJECT_AS_NO_LONGER_NEEDED(Any p0)`
#[doc(alias = "SET_OBJECT_AS_NO_LONGER_NEEDED")]
#[doc(alias = "SetObjectAsNoLongerNeeded")]
#[inline]
pub fn set_object_as_no_longer_needed(p0: Any) {
    invoke(0xA45A5C19C51DD214, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::SET_PED_AS_NO_LONGER_NEEDED` — Native ID `0xC9AB631CDA6A22BD` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedAsNoLongerNeeded`
/// - C++ signature: `void SET_PED_AS_NO_LONGER_NEEDED(Any p0)`
#[doc(alias = "SET_PED_AS_NO_LONGER_NEEDED")]
#[doc(alias = "SetPedAsNoLongerNeeded")]
#[inline]
pub fn set_ped_as_no_longer_needed(p0: Any) {
    invoke(0xC9AB631CDA6A22BD, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::SET_VEHICLE_AS_NO_LONGER_NEEDED` — Native ID `0xBE729DC69D64058B` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleAsNoLongerNeeded`
/// - C++ signature: `void SET_VEHICLE_AS_NO_LONGER_NEEDED(Any p0)`
#[doc(alias = "SET_VEHICLE_AS_NO_LONGER_NEEDED")]
#[doc(alias = "SetVehicleAsNoLongerNeeded")]
#[inline]
pub fn set_vehicle_as_no_longer_needed(p0: Any) {
    invoke(0xBE729DC69D64058B, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::SET_WAIT_FOR_COLLISIONS_BEFORE_PROBE` — Native ID `0xC556D3E2BE065033` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetWaitForCollisionsBeforeProbe`
/// - C++ signature: `void SET_WAIT_FOR_COLLISIONS_BEFORE_PROBE(Entity p0, BOOL p1)`
#[doc(alias = "SET_WAIT_FOR_COLLISIONS_BEFORE_PROBE")]
#[doc(alias = "SetWaitForCollisionsBeforeProbe")]
#[inline]
pub fn set_wait_for_collisions_before_probe(p0: Entity, p1: bool) {
    invoke(0xC556D3E2BE065033, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::STOP_ENTITY_ANIM` — Native ID `0x79216EA6879A6E26` (`corroborated`).
///
/// - FiveM Lua alias: `StopEntityAnim`
/// - C++ signature: `void STOP_ENTITY_ANIM(Entity p0, int p1, int p2, float p3)`
#[doc(alias = "STOP_ENTITY_ANIM")]
#[doc(alias = "StopEntityAnim")]
#[inline]
pub fn stop_entity_anim(p0: Entity, p1: i32, p2: i32, p3: f32) {
    invoke(0x79216EA6879A6E26, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::VI_GET_ENTITY_BONE_POSITION_PACKED` — Native ID `0x27306B56B7FA2D4E` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetEntityBonePositionPacked`
/// - C++ signature: `Vector3 VI_GET_ENTITY_BONE_POSITION_PACKED(Entity p0, int p1)`
#[doc(alias = "VI_GET_ENTITY_BONE_POSITION_PACKED")]
#[doc(alias = "ViGetEntityBonePositionPacked")]
#[inline]
pub fn vi_get_entity_bone_position_packed(p0: Entity, p1: i32) -> Vector3 {
    invoke(0x27306B56B7FA2D4E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::WOULD_ENTITY_BE_OCCLUDED` — Native ID `0x6C00D67ECAB9054D` (`corroborated`).
///
/// - FiveM Lua alias: `WouldEntityBeOccluded`
/// - C++ signature: `BOOL WOULD_ENTITY_BE_OCCLUDED(Hash p0, Vector3 p1, BOOL p2)`
#[doc(alias = "WOULD_ENTITY_BE_OCCLUDED")]
#[doc(alias = "WouldEntityBeOccluded")]
#[inline]
pub fn would_entity_be_occluded(p0: Hash, p1: Vector3, p2: bool) -> bool {
    invoke(0x6C00D67ECAB9054D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x00536222C13D725E` — Native ID `0x00536222C13D725E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x00536222C13D725E`
/// - C++ signature: `BOOL _0x00536222C13D725E(Entity p0, Entity p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x00536222C13D725E")]
#[doc(alias = "N_0x00536222C13D725E")]
#[inline]
pub fn _0x00536222c13d725e(p0: Entity, p1: Entity, p2: bool, p3: bool) -> bool {
    invoke(0x00536222C13D725E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_0x01A9E2B2E1441547` — Native ID `0x01A9E2B2E1441547` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x01A9E2B2E1441547`
/// - C++ signature: `Entity _0x01A9E2B2E1441547(int p0)`
#[doc(alias = "_0x01A9E2B2E1441547")]
#[doc(alias = "N_0x01A9E2B2E1441547")]
#[inline]
pub fn _0x01a9e2b2e1441547(p0: i32) -> Entity {
    invoke(0x01A9E2B2E1441547, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x03281C279D719709` — Native ID `0x03281C279D719709` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x03281C279D719709`
/// - C++ signature: `void _0x03281C279D719709(Entity p0, int p1)`
#[doc(alias = "_0x03281C279D719709")]
#[doc(alias = "N_0x03281C279D719709")]
#[inline]
pub fn _0x03281c279d719709(p0: Entity, p1: i32) {
    invoke(0x03281C279D719709, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x0435B9DE747F9CE2` — Native ID `0x0435B9DE747F9CE2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0435B9DE747F9CE2`
/// - C++ signature: `int _0x0435B9DE747F9CE2(int p0)`
#[doc(alias = "_0x0435B9DE747F9CE2")]
#[doc(alias = "N_0x0435B9DE747F9CE2")]
#[inline]
pub fn _0x0435b9de747f9ce2(p0: i32) -> i32 {
    invoke(0x0435B9DE747F9CE2, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x059C049A71EF20F0` — Native ID `0x059C049A71EF20F0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x059C049A71EF20F0`
/// - C++ signature: `BOOL _0x059C049A71EF20F0(int p0, Vector3 p1, float p2)`
#[doc(alias = "_0x059C049A71EF20F0")]
#[doc(alias = "N_0x059C049A71EF20F0")]
#[inline]
pub fn _0x059c049a71ef20f0(p0: i32, p1: Vector3, p2: f32) -> bool {
    invoke(0x059C049A71EF20F0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x06E02A93249AE9DD` — Native ID `0x06E02A93249AE9DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x06E02A93249AE9DD`
/// - C++ signature: `BOOL _0x06E02A93249AE9DD(Entity p0, Any p1)`
#[doc(alias = "_0x06E02A93249AE9DD")]
#[doc(alias = "N_0x06E02A93249AE9DD")]
#[inline]
pub fn _0x06e02a93249ae9dd(p0: Entity, p1: Any) -> bool {
    invoke(0x06E02A93249AE9DD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x07A22330A969A4B0` — Native ID `0x07A22330A969A4B0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x07A22330A969A4B0`
/// - C++ signature: `BOOL _0x07A22330A969A4B0(Entity p0, int p1, int p2)`
#[doc(alias = "_0x07A22330A969A4B0")]
#[doc(alias = "N_0x07A22330A969A4B0")]
#[inline]
pub fn _0x07a22330a969a4b0(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x07A22330A969A4B0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x0B9CD4714F596CF2` — Native ID `0x0B9CD4714F596CF2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0B9CD4714F596CF2`
/// - C++ signature: `float _0x0B9CD4714F596CF2(Entity p0, Entity p1, Any p2)`
#[doc(alias = "_0x0B9CD4714F596CF2")]
#[doc(alias = "N_0x0B9CD4714F596CF2")]
#[inline]
pub fn _0x0b9cd4714f596cf2(p0: Entity, p1: Entity, p2: Any) -> f32 {
    invoke(0x0B9CD4714F596CF2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x0CFD5B7FA2B4C3AC` — Native ID `0x0CFD5B7FA2B4C3AC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0CFD5B7FA2B4C3AC`
/// - C++ signature: `void _0x0CFD5B7FA2B4C3AC(Entity p0, int p1)`
#[doc(alias = "_0x0CFD5B7FA2B4C3AC")]
#[doc(alias = "N_0x0CFD5B7FA2B4C3AC")]
#[inline]
pub fn _0x0cfd5b7fa2b4c3ac(p0: Entity, p1: i32) {
    invoke(0x0CFD5B7FA2B4C3AC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x0DD94444C5DCA0B1` — Native ID `0x0DD94444C5DCA0B1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0DD94444C5DCA0B1`
/// - C++ signature: `Entity _0x0DD94444C5DCA0B1(int p0, BOOL p1)`
#[doc(alias = "_0x0DD94444C5DCA0B1")]
#[doc(alias = "N_0x0DD94444C5DCA0B1")]
#[inline]
pub fn _0x0dd94444c5dca0b1(p0: i32, p1: bool) -> Entity {
    invoke(0x0DD94444C5DCA0B1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x0E710EB3F36CCAC4` — Native ID `0x0E710EB3F36CCAC4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0E710EB3F36CCAC4`
/// - C++ signature: `void _0x0E710EB3F36CCAC4(Entity p0, Any p1)`
#[doc(alias = "_0x0E710EB3F36CCAC4")]
#[doc(alias = "N_0x0E710EB3F36CCAC4")]
#[inline]
pub fn _0x0e710eb3f36ccac4(p0: Entity, p1: Any) {
    invoke(0x0E710EB3F36CCAC4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x112DDA7969E67998` — Native ID `0x112DDA7969E67998` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x112DDA7969E67998`
/// - C++ signature: `void _0x112DDA7969E67998(Entity p0, int p1)`
#[doc(alias = "_0x112DDA7969E67998")]
#[doc(alias = "N_0x112DDA7969E67998")]
#[inline]
pub fn _0x112dda7969e67998(p0: Entity, p1: i32) {
    invoke(0x112DDA7969E67998, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x14530F74F9DD2614` — Native ID `0x14530F74F9DD2614` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x14530F74F9DD2614`
/// - C++ signature: `Any _0x14530F74F9DD2614()`
#[doc(alias = "_0x14530F74F9DD2614")]
#[doc(alias = "N_0x14530F74F9DD2614")]
#[inline]
pub fn _0x14530f74f9dd2614() -> Any {
    invoke(0x14530F74F9DD2614, |_| {})
}

/// `ENTITY::_0x1490BD4CB4A1F498` — Native ID `0x1490BD4CB4A1F498` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1490BD4CB4A1F498`
/// - C++ signature: `void _0x1490BD4CB4A1F498(Entity p0, Any p1, Any p2, Any p3, Any p4, int p5, BOOL p6, BOOL p7)`
#[doc(alias = "_0x1490BD4CB4A1F498")]
#[doc(alias = "N_0x1490BD4CB4A1F498")]
#[inline]
pub fn _0x1490bd4cb4a1f498(p0: Entity, p1: Any, p2: Any, p3: Any, p4: Any, p5: i32, p6: bool, p7: bool) {
    invoke(0x1490BD4CB4A1F498, |args| {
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

/// `ENTITY::_0x191D55E268D66BAE` — Native ID `0x191D55E268D66BAE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x191D55E268D66BAE`
/// - C++ signature: `int _0x191D55E268D66BAE(Entity p0)`
#[doc(alias = "_0x191D55E268D66BAE")]
#[doc(alias = "N_0x191D55E268D66BAE")]
#[inline]
pub fn _0x191d55e268d66bae(p0: Entity) -> i32 {
    invoke(0x191D55E268D66BAE, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x194761E6759EF93A` — Native ID `0x194761E6759EF93A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x194761E6759EF93A`
/// - C++ signature: `void _0x194761E6759EF93A(Entity p0, BOOL p1)`
#[doc(alias = "_0x194761E6759EF93A")]
#[doc(alias = "N_0x194761E6759EF93A")]
#[inline]
pub fn _0x194761e6759ef93a(p0: Entity, p1: bool) {
    invoke(0x194761E6759EF93A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x198C46E39DEC3567` — Native ID `0x198C46E39DEC3567` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x198C46E39DEC3567`
/// - C++ signature: `Entity _0x198C46E39DEC3567(Entity p0, Hash p1)`
#[doc(alias = "_0x198C46E39DEC3567")]
#[doc(alias = "N_0x198C46E39DEC3567")]
#[inline]
pub fn _0x198c46e39dec3567(p0: Entity, p1: Hash) -> Entity {
    invoke(0x198C46E39DEC3567, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x1997D1309AC36699` — Native ID `0x1997D1309AC36699` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1997D1309AC36699`
/// - C++ signature: `BOOL _0x1997D1309AC36699()`
#[doc(alias = "_0x1997D1309AC36699")]
#[doc(alias = "N_0x1997D1309AC36699")]
#[inline]
pub fn _0x1997d1309ac36699() -> bool {
    invoke(0x1997D1309AC36699, |_| {})
}

/// `ENTITY::_0x19ABD85B91CEBB7D` — Native ID `0x19ABD85B91CEBB7D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x19ABD85B91CEBB7D`
/// - C++ signature: `Any _0x19ABD85B91CEBB7D(int p0, Any p1, int p2, Any p3)`
#[doc(alias = "_0x19ABD85B91CEBB7D")]
#[doc(alias = "N_0x19ABD85B91CEBB7D")]
#[inline]
pub fn _0x19abd85b91cebb7d(p0: i32, p1: Any, p2: i32, p3: Any) -> Any {
    invoke(0x19ABD85B91CEBB7D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_0x1AD580815ED69C46` — Native ID `0x1AD580815ED69C46` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1AD580815ED69C46`
/// - C++ signature: `BOOL _0x1AD580815ED69C46(int p0)`
#[doc(alias = "_0x1AD580815ED69C46")]
#[doc(alias = "N_0x1AD580815ED69C46")]
#[inline]
pub fn _0x1ad580815ed69c46(p0: i32) -> bool {
    invoke(0x1AD580815ED69C46, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x1DF6322485C715F2` — Native ID `0x1DF6322485C715F2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1DF6322485C715F2`
/// - C++ signature: `Hash _0x1DF6322485C715F2(Entity p0, int p1, Entity p2, BOOL p3)`
#[doc(alias = "_0x1DF6322485C715F2")]
#[doc(alias = "N_0x1DF6322485C715F2")]
#[inline]
pub fn _0x1df6322485c715f2(p0: Entity, p1: i32, p2: Entity, p3: bool) -> Hash {
    invoke(0x1DF6322485C715F2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_0x1EB7555E83290BD6` — Native ID `0x1EB7555E83290BD6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1EB7555E83290BD6`
/// - C++ signature: `void _0x1EB7555E83290BD6(int p0, float p1)`
#[doc(alias = "_0x1EB7555E83290BD6")]
#[doc(alias = "N_0x1EB7555E83290BD6")]
#[inline]
pub fn _0x1eb7555e83290bd6(p0: i32, p1: f32) {
    invoke(0x1EB7555E83290BD6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x1F25C3E7BBDD3228` — Native ID `0x1F25C3E7BBDD3228` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1F25C3E7BBDD3228`
/// - C++ signature: `void _0x1F25C3E7BBDD3228(int p0, BOOL p1)`
#[doc(alias = "_0x1F25C3E7BBDD3228")]
#[doc(alias = "N_0x1F25C3E7BBDD3228")]
#[inline]
pub fn _0x1f25c3e7bbdd3228(p0: i32, p1: bool) {
    invoke(0x1F25C3E7BBDD3228, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x204CB3441F2E2F57` — Native ID `0x204CB3441F2E2F57` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x204CB3441F2E2F57`
/// - C++ signature: `void _0x204CB3441F2E2F57(Entity p0, int p1)`
#[doc(alias = "_0x204CB3441F2E2F57")]
#[doc(alias = "N_0x204CB3441F2E2F57")]
#[inline]
pub fn _0x204cb3441f2e2f57(p0: Entity, p1: i32) {
    invoke(0x204CB3441F2E2F57, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x2120C1A1A2CE9F84` — Native ID `0x2120C1A1A2CE9F84` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2120C1A1A2CE9F84`
/// - C++ signature: `void _0x2120C1A1A2CE9F84(Entity p0, BOOL p1)`
#[doc(alias = "_0x2120C1A1A2CE9F84")]
#[doc(alias = "N_0x2120C1A1A2CE9F84")]
#[inline]
pub fn _0x2120c1a1a2ce9f84(p0: Entity, p1: bool) {
    invoke(0x2120C1A1A2CE9F84, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x2203B2465619270D` — Native ID `0x2203B2465619270D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2203B2465619270D`
/// - C++ signature: `void _0x2203B2465619270D(Entity p0, BOOL p1)`
#[doc(alias = "_0x2203B2465619270D")]
#[doc(alias = "N_0x2203B2465619270D")]
#[inline]
pub fn _0x2203b2465619270d(p0: Entity, p1: bool) {
    invoke(0x2203B2465619270D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x249A764B1F4692DB` — Native ID `0x249A764B1F4692DB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x249A764B1F4692DB`
/// - C++ signature: `void _0x249A764B1F4692DB(int p0, Any p1, Any p2, Any p3, int p4)`
#[doc(alias = "_0x249A764B1F4692DB")]
#[doc(alias = "N_0x249A764B1F4692DB")]
#[inline]
pub fn _0x249a764b1f4692db(p0: i32, p1: Any, p2: Any, p3: Any, p4: i32) {
    invoke(0x249A764B1F4692DB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::_0x26DDBE5C164B6E62` — Native ID `0x26DDBE5C164B6E62` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x26DDBE5C164B6E62`
/// - C++ signature: `void _0x26DDBE5C164B6E62(Entity p0, BOOL p1)`
#[doc(alias = "_0x26DDBE5C164B6E62")]
#[doc(alias = "N_0x26DDBE5C164B6E62")]
#[inline]
pub fn _0x26ddbe5c164b6e62(p0: Entity, p1: bool) {
    invoke(0x26DDBE5C164B6E62, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x29903C7A0C637A32` — Native ID `0x29903C7A0C637A32` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x29903C7A0C637A32`
/// - C++ signature: `BOOL _0x29903C7A0C637A32(Entity p0, int p1, Any p2, Any p3, Any p4)`
#[doc(alias = "_0x29903C7A0C637A32")]
#[doc(alias = "N_0x29903C7A0C637A32")]
#[inline]
pub fn _0x29903c7a0c637a32(p0: Entity, p1: i32, p2: Any, p3: Any, p4: Any) -> bool {
    invoke(0x29903C7A0C637A32, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::_0x29D25E8CEB64B77F` — Native ID `0x29D25E8CEB64B77F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x29D25E8CEB64B77F`
/// - C++ signature: `int _0x29D25E8CEB64B77F(int p0)`
#[doc(alias = "_0x29D25E8CEB64B77F")]
#[doc(alias = "N_0x29D25E8CEB64B77F")]
#[inline]
pub fn _0x29d25e8ceb64b77f(p0: i32) -> i32 {
    invoke(0x29D25E8CEB64B77F, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x2C729AAE36200A80` — Native ID `0x2C729AAE36200A80` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2C729AAE36200A80`
/// - C++ signature: `BOOL _0x2C729AAE36200A80(Entity p0, Any p1)`
#[doc(alias = "_0x2C729AAE36200A80")]
#[doc(alias = "N_0x2C729AAE36200A80")]
#[inline]
pub fn _0x2c729aae36200a80(p0: Entity, p1: Any) -> bool {
    invoke(0x2C729AAE36200A80, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x2DAD857725B788D7` — Native ID `0x2DAD857725B788D7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2DAD857725B788D7`
/// - C++ signature: `int _0x2DAD857725B788D7(Entity p0)`
#[doc(alias = "_0x2DAD857725B788D7")]
#[doc(alias = "N_0x2DAD857725B788D7")]
#[inline]
pub fn _0x2dad857725b788d7(p0: Entity) -> i32 {
    invoke(0x2DAD857725B788D7, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x2E3C18BC20C353DB` — Native ID `0x2E3C18BC20C353DB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2E3C18BC20C353DB`
/// - C++ signature: `BOOL _0x2E3C18BC20C353DB(Entity p0, int p1)`
#[doc(alias = "_0x2E3C18BC20C353DB")]
#[doc(alias = "N_0x2E3C18BC20C353DB")]
#[inline]
pub fn _0x2e3c18bc20c353db(p0: Entity, p1: i32) -> bool {
    invoke(0x2E3C18BC20C353DB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x2FAA28C16C830F1C` — Native ID `0x2FAA28C16C830F1C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2FAA28C16C830F1C`
/// - C++ signature: `Any _0x2FAA28C16C830F1C(Entity p0)`
#[doc(alias = "_0x2FAA28C16C830F1C")]
#[doc(alias = "N_0x2FAA28C16C830F1C")]
#[inline]
pub fn _0x2faa28c16c830f1c(p0: Entity) -> Any {
    invoke(0x2FAA28C16C830F1C, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x32B9C4778D77BFAA` — Native ID `0x32B9C4778D77BFAA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x32B9C4778D77BFAA`
/// - C++ signature: `Entity _0x32B9C4778D77BFAA(Entity p0)`
#[doc(alias = "_0x32B9C4778D77BFAA")]
#[doc(alias = "N_0x32B9C4778D77BFAA")]
#[inline]
pub fn _0x32b9c4778d77bfaa(p0: Entity) -> Entity {
    invoke(0x32B9C4778D77BFAA, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x3301ED661ADF9363` — Native ID `0x3301ED661ADF9363` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3301ED661ADF9363`
/// - C++ signature: `void _0x3301ED661ADF9363(Entity p0, BOOL p1)`
#[doc(alias = "_0x3301ED661ADF9363")]
#[doc(alias = "N_0x3301ED661ADF9363")]
#[inline]
pub fn _0x3301ed661adf9363(p0: Entity, p1: bool) {
    invoke(0x3301ED661ADF9363, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x3585EE0796705488` — Native ID `0x3585EE0796705488` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3585EE0796705488`
/// - C++ signature: `int _0x3585EE0796705488(Entity p0, int p1)`
#[doc(alias = "_0x3585EE0796705488")]
#[doc(alias = "N_0x3585EE0796705488")]
#[inline]
pub fn _0x3585ee0796705488(p0: Entity, p1: i32) -> i32 {
    invoke(0x3585EE0796705488, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x386EFFA38B75F0DE` — Native ID `0x386EFFA38B75F0DE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x386EFFA38B75F0DE`
/// - C++ signature: `BOOL _0x386EFFA38B75F0DE(Entity p0)`
#[doc(alias = "_0x386EFFA38B75F0DE")]
#[doc(alias = "N_0x386EFFA38B75F0DE")]
#[inline]
pub fn _0x386effa38b75f0de(p0: Entity) -> bool {
    invoke(0x386EFFA38B75F0DE, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x3980B5AE465105CB` — Native ID `0x3980B5AE465105CB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3980B5AE465105CB`
/// - C++ signature: `int _0x3980B5AE465105CB(Entity p0, Vector3 p1, int p2)`
#[doc(alias = "_0x3980B5AE465105CB")]
#[doc(alias = "N_0x3980B5AE465105CB")]
#[inline]
pub fn _0x3980b5ae465105cb(p0: Entity, p1: Vector3, p2: i32) -> i32 {
    invoke(0x3980B5AE465105CB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x3BFBC0CDD9318DB2` — Native ID `0x3BFBC0CDD9318DB2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3BFBC0CDD9318DB2`
/// - C++ signature: `int _0x3BFBC0CDD9318DB2(Entity p0)`
#[doc(alias = "_0x3BFBC0CDD9318DB2")]
#[doc(alias = "N_0x3BFBC0CDD9318DB2")]
#[inline]
pub fn _0x3bfbc0cdd9318db2(p0: Entity) -> i32 {
    invoke(0x3BFBC0CDD9318DB2, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x3CE405F3E671A847` — Native ID `0x3CE405F3E671A847` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3CE405F3E671A847`
/// - C++ signature: `void _0x3CE405F3E671A847(Any p0)`
#[doc(alias = "_0x3CE405F3E671A847")]
#[doc(alias = "N_0x3CE405F3E671A847")]
#[inline]
pub fn _0x3ce405f3e671a847(p0: Any) {
    invoke(0x3CE405F3E671A847, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x3DD1902544B361DE` — Native ID `0x3DD1902544B361DE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3DD1902544B361DE`
/// - C++ signature: `void _0x3DD1902544B361DE(Any p0)`
#[doc(alias = "_0x3DD1902544B361DE")]
#[doc(alias = "N_0x3DD1902544B361DE")]
#[inline]
pub fn _0x3dd1902544b361de(p0: Any) {
    invoke(0x3DD1902544B361DE, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x41A3B779106F0024` — Native ID `0x41A3B779106F0024` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x41A3B779106F0024`
/// - C++ signature: `int _0x41A3B779106F0024(int p0, BOOL p1, BOOL p2, int p3, BOOL p4, float p5)`
#[doc(alias = "_0x41A3B779106F0024")]
#[doc(alias = "N_0x41A3B779106F0024")]
#[inline]
pub fn _0x41a3b779106f0024(p0: i32, p1: bool, p2: bool, p3: i32, p4: bool, p5: f32) -> i32 {
    invoke(0x41A3B779106F0024, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::_0x42941DA5FAB0C91A` — Native ID `0x42941DA5FAB0C91A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x42941DA5FAB0C91A`
/// - C++ signature: `Entity _0x42941DA5FAB0C91A(int p0)`
#[doc(alias = "_0x42941DA5FAB0C91A")]
#[doc(alias = "N_0x42941DA5FAB0C91A")]
#[inline]
pub fn _0x42941da5fab0c91a(p0: i32) -> Entity {
    invoke(0x42941DA5FAB0C91A, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x473BB18D1D7C82E9` — Native ID `0x473BB18D1D7C82E9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x473BB18D1D7C82E9`
/// - C++ signature: `BOOL _0x473BB18D1D7C82E9(Entity p0)`
#[doc(alias = "_0x473BB18D1D7C82E9")]
#[doc(alias = "N_0x473BB18D1D7C82E9")]
#[inline]
pub fn _0x473bb18d1d7c82e9(p0: Entity) -> bool {
    invoke(0x473BB18D1D7C82E9, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x4773360D08FBE3F7` — Native ID `0x4773360D08FBE3F7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4773360D08FBE3F7`
/// - C++ signature: `void _0x4773360D08FBE3F7(Entity p0, int p1, float p2)`
#[doc(alias = "_0x4773360D08FBE3F7")]
#[doc(alias = "N_0x4773360D08FBE3F7")]
#[inline]
pub fn _0x4773360d08fbe3f7(p0: Entity, p1: i32, p2: f32) {
    invoke(0x4773360D08FBE3F7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x47D1C2D7C2382381` — Native ID `0x47D1C2D7C2382381` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x47D1C2D7C2382381`
/// - C++ signature: `void _0x47D1C2D7C2382381(Entity p0, int p1, int p2)`
#[doc(alias = "_0x47D1C2D7C2382381")]
#[doc(alias = "N_0x47D1C2D7C2382381")]
#[inline]
pub fn _0x47d1c2d7c2382381(p0: Entity, p1: i32, p2: i32) {
    invoke(0x47D1C2D7C2382381, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x48A2E72C85A0662A` — Native ID `0x48A2E72C85A0662A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48A2E72C85A0662A`
/// - C++ signature: `void _0x48A2E72C85A0662A(int p0, Entity p1, int p2)`
#[doc(alias = "_0x48A2E72C85A0662A")]
#[doc(alias = "N_0x48A2E72C85A0662A")]
#[inline]
pub fn _0x48a2e72c85a0662a(p0: i32, p1: Entity, p2: i32) {
    invoke(0x48A2E72C85A0662A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x4D5D5F12195FFEEE` — Native ID `0x4D5D5F12195FFEEE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4D5D5F12195FFEEE`
/// - C++ signature: `void _0x4D5D5F12195FFEEE(Entity p0, int p1)`
#[doc(alias = "_0x4D5D5F12195FFEEE")]
#[doc(alias = "N_0x4D5D5F12195FFEEE")]
#[inline]
pub fn _0x4d5d5f12195ffeee(p0: Entity, p1: i32) {
    invoke(0x4D5D5F12195FFEEE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x516368F76EA0F2D6` — Native ID `0x516368F76EA0F2D6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x516368F76EA0F2D6`
/// - C++ signature: `void _0x516368F76EA0F2D6(Any p0)`
#[doc(alias = "_0x516368F76EA0F2D6")]
#[doc(alias = "N_0x516368F76EA0F2D6")]
#[inline]
pub fn _0x516368f76ea0f2d6(p0: Any) {
    invoke(0x516368F76EA0F2D6, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x51E810D95B44FFF6` — Native ID `0x51E810D95B44FFF6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x51E810D95B44FFF6`
/// - C++ signature: `void _0x51E810D95B44FFF6(int p0, float p1, float p2, float p3)`
#[doc(alias = "_0x51E810D95B44FFF6")]
#[doc(alias = "N_0x51E810D95B44FFF6")]
#[inline]
pub fn _0x51e810d95b44fff6(p0: i32, p1: f32, p2: f32, p3: f32) {
    invoke(0x51E810D95B44FFF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_0x547E6D1C1BBD6D88` — Native ID `0x547E6D1C1BBD6D88` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x547E6D1C1BBD6D88`
/// - C++ signature: `void _0x547E6D1C1BBD6D88(int p0, int p1, float p2)`
#[doc(alias = "_0x547E6D1C1BBD6D88")]
#[doc(alias = "N_0x547E6D1C1BBD6D88")]
#[inline]
pub fn _0x547e6d1c1bbd6d88(p0: i32, p1: i32, p2: f32) {
    invoke(0x547E6D1C1BBD6D88, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x562E4C2A72A20A2F` — Native ID `0x562E4C2A72A20A2F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x562E4C2A72A20A2F`
/// - C++ signature: `Entity _0x562E4C2A72A20A2F(Entity p0)`
#[doc(alias = "_0x562E4C2A72A20A2F")]
#[doc(alias = "N_0x562E4C2A72A20A2F")]
#[inline]
pub fn _0x562e4c2a72a20a2f(p0: Entity) -> Entity {
    invoke(0x562E4C2A72A20A2F, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x57979A4864FDF531` — Native ID `0x57979A4864FDF531` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x57979A4864FDF531`
/// - C++ signature: `BOOL _0x57979A4864FDF531(Entity p0)`
#[doc(alias = "_0x57979A4864FDF531")]
#[doc(alias = "N_0x57979A4864FDF531")]
#[inline]
pub fn _0x57979a4864fdf531(p0: Entity) -> bool {
    invoke(0x57979A4864FDF531, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x58257ED08C62A66A` — Native ID `0x58257ED08C62A66A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x58257ED08C62A66A`
/// - C++ signature: `BOOL _0x58257ED08C62A66A(int p0)`
#[doc(alias = "_0x58257ED08C62A66A")]
#[doc(alias = "N_0x58257ED08C62A66A")]
#[inline]
pub fn _0x58257ed08c62a66a(p0: i32) -> bool {
    invoke(0x58257ED08C62A66A, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x58B21C715DBFC527` — Native ID `0x58B21C715DBFC527` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x58B21C715DBFC527`
/// - C++ signature: `void _0x58B21C715DBFC527(Entity p0, Any p1)`
#[doc(alias = "_0x58B21C715DBFC527")]
#[doc(alias = "N_0x58B21C715DBFC527")]
#[inline]
pub fn _0x58b21c715dbfc527(p0: Entity, p1: Any) {
    invoke(0x58B21C715DBFC527, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x5A45C32091206DB5` — Native ID `0x5A45C32091206DB5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5A45C32091206DB5`
/// - C++ signature: `void _0x5A45C32091206DB5(Entity p0, BOOL p1)`
#[doc(alias = "_0x5A45C32091206DB5")]
#[doc(alias = "N_0x5A45C32091206DB5")]
#[inline]
pub fn _0x5a45c32091206db5(p0: Entity, p1: bool) {
    invoke(0x5A45C32091206DB5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x5BCEDE49ECAADB25` — Native ID `0x5BCEDE49ECAADB25` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5BCEDE49ECAADB25`
/// - C++ signature: `BOOL _0x5BCEDE49ECAADB25(int p0)`
#[doc(alias = "_0x5BCEDE49ECAADB25")]
#[doc(alias = "N_0x5BCEDE49ECAADB25")]
#[inline]
pub fn _0x5bcede49ecaadb25(p0: i32) -> bool {
    invoke(0x5BCEDE49ECAADB25, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x5BEB396E809C3855` — Native ID `0x5BEB396E809C3855` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5BEB396E809C3855`
/// - C++ signature: `void _0x5BEB396E809C3855(Entity p0, Any p1, Any p2)`
#[doc(alias = "_0x5BEB396E809C3855")]
#[doc(alias = "N_0x5BEB396E809C3855")]
#[inline]
pub fn _0x5beb396e809c3855(p0: Entity, p1: Any, p2: Any) {
    invoke(0x5BEB396E809C3855, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x5D24D958058FF276` — Native ID `0x5D24D958058FF276` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5D24D958058FF276`
/// - C++ signature: `BOOL _0x5D24D958058FF276(Entity p0)`
#[doc(alias = "_0x5D24D958058FF276")]
#[doc(alias = "N_0x5D24D958058FF276")]
#[inline]
pub fn _0x5d24d958058ff276(p0: Entity) -> bool {
    invoke(0x5D24D958058FF276, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x5DC1ECAACB63CB15` — Native ID `0x5DC1ECAACB63CB15` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5DC1ECAACB63CB15`
/// - C++ signature: `int _0x5DC1ECAACB63CB15(Entity p0)`
#[doc(alias = "_0x5DC1ECAACB63CB15")]
#[doc(alias = "N_0x5DC1ECAACB63CB15")]
#[inline]
pub fn _0x5dc1ecaacb63cb15(p0: Entity) -> i32 {
    invoke(0x5DC1ECAACB63CB15, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x618BFCE29642D86F` — Native ID `0x618BFCE29642D86F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x618BFCE29642D86F`
/// - C++ signature: `void _0x618BFCE29642D86F(Entity p0, BOOL p1, int p2)`
#[doc(alias = "_0x618BFCE29642D86F")]
#[doc(alias = "N_0x618BFCE29642D86F")]
#[inline]
pub fn _0x618bfce29642d86f(p0: Entity, p1: bool, p2: i32) {
    invoke(0x618BFCE29642D86F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x633C38B091D470EE` — Native ID `0x633C38B091D470EE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x633C38B091D470EE`
/// - C++ signature: `BOOL _0x633C38B091D470EE(Entity p0)`
#[doc(alias = "_0x633C38B091D470EE")]
#[doc(alias = "N_0x633C38B091D470EE")]
#[inline]
pub fn _0x633c38b091d470ee(p0: Entity) -> bool {
    invoke(0x633C38B091D470EE, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x676986FEB9A66C53` — Native ID `0x676986FEB9A66C53` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x676986FEB9A66C53`
/// - C++ signature: `void _0x676986FEB9A66C53(Entity p0, BOOL p1)`
#[doc(alias = "_0x676986FEB9A66C53")]
#[doc(alias = "N_0x676986FEB9A66C53")]
#[inline]
pub fn _0x676986feb9a66c53(p0: Entity, p1: bool) {
    invoke(0x676986FEB9A66C53, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x68E60CFD8037E898` — Native ID `0x68E60CFD8037E898` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x68E60CFD8037E898`
/// - C++ signature: `void _0x68E60CFD8037E898(int p0, float p1)`
#[doc(alias = "_0x68E60CFD8037E898")]
#[doc(alias = "N_0x68E60CFD8037E898")]
#[inline]
pub fn _0x68e60cfd8037e898(p0: i32, p1: f32) {
    invoke(0x68E60CFD8037E898, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x69BBC28AFCC0AD86` — Native ID `0x69BBC28AFCC0AD86` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x69BBC28AFCC0AD86`
/// - C++ signature: `Any _0x69BBC28AFCC0AD86(Entity p0, int p1, Hash p2)`
#[doc(alias = "_0x69BBC28AFCC0AD86")]
#[doc(alias = "N_0x69BBC28AFCC0AD86")]
#[inline]
pub fn _0x69bbc28afcc0ad86(p0: Entity, p1: i32, p2: Hash) -> Any {
    invoke(0x69BBC28AFCC0AD86, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x6A19993CF58EAD74` — Native ID `0x6A19993CF58EAD74` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A19993CF58EAD74`
/// - C++ signature: `BOOL _0x6A19993CF58EAD74(int p0, int p1, Any p2)`
#[doc(alias = "_0x6A19993CF58EAD74")]
#[doc(alias = "N_0x6A19993CF58EAD74")]
#[inline]
pub fn _0x6a19993cf58ead74(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x6A19993CF58EAD74, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x6FE0A6811EB17395` — Native ID `0x6FE0A6811EB17395` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6FE0A6811EB17395`
/// - C++ signature: `BOOL _0x6FE0A6811EB17395(int p0)`
#[doc(alias = "_0x6FE0A6811EB17395")]
#[doc(alias = "N_0x6FE0A6811EB17395")]
#[inline]
pub fn _0x6fe0a6811eb17395(p0: i32) -> bool {
    invoke(0x6FE0A6811EB17395, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x6FE4EF4D0BD57244` — Native ID `0x6FE4EF4D0BD57244` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6FE4EF4D0BD57244`
/// - C++ signature: `void _0x6FE4EF4D0BD57244(Entity p0, Entity p1)`
#[doc(alias = "_0x6FE4EF4D0BD57244")]
#[doc(alias = "N_0x6FE4EF4D0BD57244")]
#[inline]
pub fn _0x6fe4ef4d0bd57244(p0: Entity, p1: Entity) {
    invoke(0x6FE4EF4D0BD57244, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x723168B594433AC4` — Native ID `0x723168B594433AC4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x723168B594433AC4`
/// - C++ signature: `BOOL _0x723168B594433AC4(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x723168B594433AC4")]
#[doc(alias = "N_0x723168B594433AC4")]
#[inline]
pub fn _0x723168b594433ac4(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0x723168B594433AC4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x78CFC908AAEA8DE0` — Native ID `0x78CFC908AAEA8DE0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x78CFC908AAEA8DE0`
/// - C++ signature: `BOOL _0x78CFC908AAEA8DE0(Entity p0)`
#[doc(alias = "_0x78CFC908AAEA8DE0")]
#[doc(alias = "N_0x78CFC908AAEA8DE0")]
#[inline]
pub fn _0x78cfc908aaea8de0(p0: Entity) -> bool {
    invoke(0x78CFC908AAEA8DE0, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x7907CD4D8D69CD89` — Native ID `0x7907CD4D8D69CD89` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7907CD4D8D69CD89`
/// - C++ signature: `BOOL _0x7907CD4D8D69CD89(Entity p0, int p1, int p2)`
#[doc(alias = "_0x7907CD4D8D69CD89")]
#[doc(alias = "N_0x7907CD4D8D69CD89")]
#[inline]
pub fn _0x7907cd4d8d69cd89(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x7907CD4D8D69CD89, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x7B3970ECBECF5106` — Native ID `0x7B3970ECBECF5106` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7B3970ECBECF5106`
/// - C++ signature: `void _0x7B3970ECBECF5106(Entity p0, Vector3 p1)`
#[doc(alias = "_0x7B3970ECBECF5106")]
#[doc(alias = "N_0x7B3970ECBECF5106")]
#[inline]
pub fn _0x7b3970ecbecf5106(p0: Entity, p1: Vector3) {
    invoke(0x7B3970ECBECF5106, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x7B6D151AC33AA2EA` — Native ID `0x7B6D151AC33AA2EA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7B6D151AC33AA2EA`
/// - C++ signature: `void _0x7B6D151AC33AA2EA(Entity p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x7B6D151AC33AA2EA")]
#[doc(alias = "N_0x7B6D151AC33AA2EA")]
#[inline]
pub fn _0x7b6d151ac33aa2ea(p0: Entity, p1: i32, p2: bool, p3: bool) {
    invoke(0x7B6D151AC33AA2EA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_0x7F09F2655807E344` — Native ID `0x7F09F2655807E344` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7F09F2655807E344`
/// - C++ signature: `BOOL _0x7F09F2655807E344(Entity p0, BOOL p1)`
#[doc(alias = "_0x7F09F2655807E344")]
#[doc(alias = "N_0x7F09F2655807E344")]
#[inline]
pub fn _0x7f09f2655807e344(p0: Entity, p1: bool) -> bool {
    invoke(0x7F09F2655807E344, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x7F9A6E15A1DEBEED` — Native ID `0x7F9A6E15A1DEBEED` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7F9A6E15A1DEBEED`
/// - C++ signature: `Vector3 _0x7F9A6E15A1DEBEED(Entity p0, int p1)`
#[doc(alias = "_0x7F9A6E15A1DEBEED")]
#[doc(alias = "N_0x7F9A6E15A1DEBEED")]
#[inline]
pub fn _0x7f9a6e15a1debeed(p0: Entity, p1: i32) -> Vector3 {
    invoke(0x7F9A6E15A1DEBEED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x80A59E1951907606` — Native ID `0x80A59E1951907606` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x80A59E1951907606`
/// - C++ signature: `BOOL _0x80A59E1951907606(Entity p0)`
#[doc(alias = "_0x80A59E1951907606")]
#[doc(alias = "N_0x80A59E1951907606")]
#[inline]
pub fn _0x80a59e1951907606(p0: Entity) -> bool {
    invoke(0x80A59E1951907606, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x8328220B8FBD3BF3` — Native ID `0x8328220B8FBD3BF3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8328220B8FBD3BF3`
/// - C++ signature: `Any _0x8328220B8FBD3BF3()`
#[doc(alias = "_0x8328220B8FBD3BF3")]
#[doc(alias = "N_0x8328220B8FBD3BF3")]
#[inline]
pub fn _0x8328220b8fbd3bf3() -> Any {
    invoke(0x8328220B8FBD3BF3, |_| {})
}

/// `ENTITY::_0x8414D42F14B206A7` — Native ID `0x8414D42F14B206A7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8414D42F14B206A7`
/// - C++ signature: `void _0x8414D42F14B206A7(Entity p0, int p1, Hash p2)`
#[doc(alias = "_0x8414D42F14B206A7")]
#[doc(alias = "N_0x8414D42F14B206A7")]
#[inline]
pub fn _0x8414d42f14b206a7(p0: Entity, p1: i32, p2: Hash) {
    invoke(0x8414D42F14B206A7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x84E5854E21FEB0E7` — Native ID `0x84E5854E21FEB0E7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x84E5854E21FEB0E7`
/// - C++ signature: `BOOL _0x84E5854E21FEB0E7(Entity p0, int p1)`
#[doc(alias = "_0x84E5854E21FEB0E7")]
#[doc(alias = "N_0x84E5854E21FEB0E7")]
#[inline]
pub fn _0x84e5854e21feb0e7(p0: Entity, p1: i32) -> bool {
    invoke(0x84E5854E21FEB0E7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x887F389DDD2CD743` — Native ID `0x887F389DDD2CD743` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x887F389DDD2CD743`
/// - C++ signature: `BOOL _0x887F389DDD2CD743(Entity p0, Entity p1, int p2, int p3, BOOL p4, BOOL p5)`
#[doc(alias = "_0x887F389DDD2CD743")]
#[doc(alias = "N_0x887F389DDD2CD743")]
#[inline]
pub fn _0x887f389ddd2cd743(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: bool, p5: bool) -> bool {
    invoke(0x887F389DDD2CD743, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::_0x899A7A8AEDA43CE7` — Native ID `0x899A7A8AEDA43CE7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x899A7A8AEDA43CE7`
/// - C++ signature: `void _0x899A7A8AEDA43CE7(Any p0)`
#[doc(alias = "_0x899A7A8AEDA43CE7")]
#[doc(alias = "N_0x899A7A8AEDA43CE7")]
#[inline]
pub fn _0x899a7a8aeda43ce7(p0: Any) {
    invoke(0x899A7A8AEDA43CE7, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x8D49840EF45D8215` — Native ID `0x8D49840EF45D8215` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8D49840EF45D8215`
/// - C++ signature: `void _0x8D49840EF45D8215(int p0, Vector3 p1, float p2, BOOL p3, BOOL p4, BOOL p5, BOOL p6)`
#[doc(alias = "_0x8D49840EF45D8215")]
#[doc(alias = "N_0x8D49840EF45D8215")]
#[inline]
pub fn _0x8d49840ef45d8215(p0: i32, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: bool, p6: bool) {
    invoke(0x8D49840EF45D8215, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `ENTITY::_0x8F9A393434BD93EF` — Native ID `0x8F9A393434BD93EF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F9A393434BD93EF`
/// - C++ signature: `Entity _0x8F9A393434BD93EF(Entity p0)`
#[doc(alias = "_0x8F9A393434BD93EF")]
#[doc(alias = "N_0x8F9A393434BD93EF")]
#[inline]
pub fn _0x8f9a393434bd93ef(p0: Entity) -> Entity {
    invoke(0x8F9A393434BD93EF, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x90764633157666D2` — Native ID `0x90764633157666D2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x90764633157666D2`
/// - C++ signature: `BOOL _0x90764633157666D2(Entity p0, int p1, Any p2, Any p3, BOOL p4)`
#[doc(alias = "_0x90764633157666D2")]
#[doc(alias = "N_0x90764633157666D2")]
#[inline]
pub fn _0x90764633157666d2(p0: Entity, p1: i32, p2: Any, p3: Any, p4: bool) -> bool {
    invoke(0x90764633157666D2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::_0x9260B80BE1CB2C3A` — Native ID `0x9260B80BE1CB2C3A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9260B80BE1CB2C3A`
/// - C++ signature: `void _0x9260B80BE1CB2C3A(int p0, Entity p1)`
#[doc(alias = "_0x9260B80BE1CB2C3A")]
#[doc(alias = "N_0x9260B80BE1CB2C3A")]
#[inline]
pub fn _0x9260b80be1cb2c3a(p0: i32, p1: Entity) {
    invoke(0x9260B80BE1CB2C3A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x935E617EC43B0E02` — Native ID `0x935E617EC43B0E02` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x935E617EC43B0E02`
/// - C++ signature: `BOOL _0x935E617EC43B0E02(Entity p0, int p1, int p2)`
#[doc(alias = "_0x935E617EC43B0E02")]
#[doc(alias = "N_0x935E617EC43B0E02")]
#[inline]
pub fn _0x935e617ec43b0e02(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x935E617EC43B0E02, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0x93B20676CEE6B075` — Native ID `0x93B20676CEE6B075` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x93B20676CEE6B075`
/// - C++ signature: `BOOL _0x93B20676CEE6B075(Entity p0, int p1)`
#[doc(alias = "_0x93B20676CEE6B075")]
#[doc(alias = "N_0x93B20676CEE6B075")]
#[inline]
pub fn _0x93b20676cee6b075(p0: Entity, p1: i32) -> bool {
    invoke(0x93B20676CEE6B075, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x945ACBE05BE60650` — Native ID `0x945ACBE05BE60650` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x945ACBE05BE60650`
/// - C++ signature: `void _0x945ACBE05BE60650(Entity p0, Hash p1)`
#[doc(alias = "_0x945ACBE05BE60650")]
#[doc(alias = "N_0x945ACBE05BE60650")]
#[inline]
pub fn _0x945acbe05be60650(p0: Entity, p1: Hash) {
    invoke(0x945ACBE05BE60650, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x9DE59DC1E06795F6` — Native ID `0x9DE59DC1E06795F6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9DE59DC1E06795F6`
/// - C++ signature: `Hash _0x9DE59DC1E06795F6(int p0)`
#[doc(alias = "_0x9DE59DC1E06795F6")]
#[doc(alias = "N_0x9DE59DC1E06795F6")]
#[inline]
pub fn _0x9de59dc1e06795f6(p0: i32) -> Hash {
    invoke(0x9DE59DC1E06795F6, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x9E147BC5472B7FB4` — Native ID `0x9E147BC5472B7FB4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9E147BC5472B7FB4`
/// - C++ signature: `void _0x9E147BC5472B7FB4(int p0, BOOL p1)`
#[doc(alias = "_0x9E147BC5472B7FB4")]
#[doc(alias = "N_0x9E147BC5472B7FB4")]
#[inline]
pub fn _0x9e147bc5472b7fb4(p0: i32, p1: bool) {
    invoke(0x9E147BC5472B7FB4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0x9F5C8751A026B099` — Native ID `0x9F5C8751A026B099` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9F5C8751A026B099`
/// - C++ signature: `BOOL _0x9F5C8751A026B099(Entity p0)`
#[doc(alias = "_0x9F5C8751A026B099")]
#[doc(alias = "N_0x9F5C8751A026B099")]
#[inline]
pub fn _0x9f5c8751a026b099(p0: Entity) -> bool {
    invoke(0x9F5C8751A026B099, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0x9FBD092A5F0B2ED2` — Native ID `0x9FBD092A5F0B2ED2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9FBD092A5F0B2ED2`
/// - C++ signature: `void _0x9FBD092A5F0B2ED2(Entity p0, BOOL p1)`
#[doc(alias = "_0x9FBD092A5F0B2ED2")]
#[doc(alias = "N_0x9FBD092A5F0B2ED2")]
#[inline]
pub fn _0x9fbd092a5f0b2ed2(p0: Entity, p1: bool) {
    invoke(0x9FBD092A5F0B2ED2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xA0C567B69BADE54D` — Native ID `0xA0C567B69BADE54D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA0C567B69BADE54D`
/// - C++ signature: `void _0xA0C567B69BADE54D(Entity p0, BOOL p1)`
#[doc(alias = "_0xA0C567B69BADE54D")]
#[doc(alias = "N_0xA0C567B69BADE54D")]
#[inline]
pub fn _0xa0c567b69bade54d(p0: Entity, p1: bool) {
    invoke(0xA0C567B69BADE54D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xA209FC5638E6AE66` — Native ID `0xA209FC5638E6AE66` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA209FC5638E6AE66`
/// - C++ signature: `void _0xA209FC5638E6AE66(Any p0, Any p1, BOOL p2)`
#[doc(alias = "_0xA209FC5638E6AE66")]
#[doc(alias = "N_0xA209FC5638E6AE66")]
#[inline]
pub fn _0xa209fc5638e6ae66(p0: Any, p1: Any, p2: bool) {
    invoke(0xA209FC5638E6AE66, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xA558E927B96DD88C` — Native ID `0xA558E927B96DD88C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA558E927B96DD88C`
/// - C++ signature: `float _0xA558E927B96DD88C(Entity p0)`
#[doc(alias = "_0xA558E927B96DD88C")]
#[doc(alias = "N_0xA558E927B96DD88C")]
#[inline]
pub fn _0xa558e927b96dd88c(p0: Entity) -> f32 {
    invoke(0xA558E927B96DD88C, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xA62271C0366ECBA9` — Native ID `0xA62271C0366ECBA9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA62271C0366ECBA9`
/// - C++ signature: `BOOL _0xA62271C0366ECBA9(int p0)`
#[doc(alias = "_0xA62271C0366ECBA9")]
#[doc(alias = "N_0xA62271C0366ECBA9")]
#[inline]
pub fn _0xa62271c0366ecba9(p0: i32) -> bool {
    invoke(0xA62271C0366ECBA9, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xA91FFB6553372997` — Native ID `0xA91FFB6553372997` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA91FFB6553372997`
/// - C++ signature: `void _0xA91FFB6553372997(Entity p0, int p1)`
#[doc(alias = "_0xA91FFB6553372997")]
#[doc(alias = "N_0xA91FFB6553372997")]
#[inline]
pub fn _0xa91ffb6553372997(p0: Entity, p1: i32) {
    invoke(0xA91FFB6553372997, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xAC491CAF5FD9421C` — Native ID `0xAC491CAF5FD9421C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAC491CAF5FD9421C`
/// - C++ signature: `void _0xAC491CAF5FD9421C(int p0, BOOL p1)`
#[doc(alias = "_0xAC491CAF5FD9421C")]
#[doc(alias = "N_0xAC491CAF5FD9421C")]
#[inline]
pub fn _0xac491caf5fd9421c(p0: i32, p1: bool) {
    invoke(0xAC491CAF5FD9421C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xAEB48D53CC973E22` — Native ID `0xAEB48D53CC973E22` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAEB48D53CC973E22`
/// - C++ signature: `BOOL _0xAEB48D53CC973E22(Entity p0, int p1, int p2)`
#[doc(alias = "_0xAEB48D53CC973E22")]
#[doc(alias = "N_0xAEB48D53CC973E22")]
#[inline]
pub fn _0xaeb48d53cc973e22(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0xAEB48D53CC973E22, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xB3F771DE11164B26` — Native ID `0xB3F771DE11164B26` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB3F771DE11164B26`
/// - C++ signature: `BOOL _0xB3F771DE11164B26(Entity p0, Any p1, Any p2)`
#[doc(alias = "_0xB3F771DE11164B26")]
#[doc(alias = "N_0xB3F771DE11164B26")]
#[inline]
pub fn _0xb3f771de11164b26(p0: Entity, p1: Any, p2: Any) -> bool {
    invoke(0xB3F771DE11164B26, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xB40DF5812D83D419` — Native ID `0xB40DF5812D83D419` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB40DF5812D83D419`
/// - C++ signature: `int _0xB40DF5812D83D419(Entity p0)`
#[doc(alias = "_0xB40DF5812D83D419")]
#[doc(alias = "N_0xB40DF5812D83D419")]
#[inline]
pub fn _0xb40df5812d83d419(p0: Entity) -> i32 {
    invoke(0xB40DF5812D83D419, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xB55A9FF9567B7181` — Native ID `0xB55A9FF9567B7181` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB55A9FF9567B7181`
/// - C++ signature: `BOOL _0xB55A9FF9567B7181(int p0)`
#[doc(alias = "_0xB55A9FF9567B7181")]
#[doc(alias = "N_0xB55A9FF9567B7181")]
#[inline]
pub fn _0xb55a9ff9567b7181(p0: i32) -> bool {
    invoke(0xB55A9FF9567B7181, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xB7CABC5805CB43F8` — Native ID `0xB7CABC5805CB43F8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB7CABC5805CB43F8`
/// - C++ signature: `BOOL _0xB7CABC5805CB43F8(Entity p0)`
#[doc(alias = "_0xB7CABC5805CB43F8")]
#[doc(alias = "N_0xB7CABC5805CB43F8")]
#[inline]
pub fn _0xb7cabc5805cb43f8(p0: Entity) -> bool {
    invoke(0xB7CABC5805CB43F8, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xB814DD7D7D67D47D` — Native ID `0xB814DD7D7D67D47D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB814DD7D7D67D47D`
/// - C++ signature: `void _0xB814DD7D7D67D47D(Entity p0, int p1, Hash p2)`
#[doc(alias = "_0xB814DD7D7D67D47D")]
#[doc(alias = "N_0xB814DD7D7D67D47D")]
#[inline]
pub fn _0xb814dd7d7d67d47d(p0: Entity, p1: i32, p2: Hash) {
    invoke(0xB814DD7D7D67D47D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xB89B3E498232E254` — Native ID `0xB89B3E498232E254` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB89B3E498232E254`
/// - C++ signature: `void _0xB89B3E498232E254(Entity p0, BOOL p1)`
#[doc(alias = "_0xB89B3E498232E254")]
#[doc(alias = "N_0xB89B3E498232E254")]
#[inline]
pub fn _0xb89b3e498232e254(p0: Entity, p1: bool) {
    invoke(0xB89B3E498232E254, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xB996FBF1B9CC5802` — Native ID `0xB996FBF1B9CC5802` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB996FBF1B9CC5802`
/// - C++ signature: `int _0xB996FBF1B9CC5802(int p0)`
#[doc(alias = "_0xB996FBF1B9CC5802")]
#[doc(alias = "N_0xB996FBF1B9CC5802")]
#[inline]
pub fn _0xb996fbf1b9cc5802(p0: i32) -> i32 {
    invoke(0xB996FBF1B9CC5802, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xBA0B3E22173F9FD0` — Native ID `0xBA0B3E22173F9FD0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBA0B3E22173F9FD0`
/// - C++ signature: `BOOL _0xBA0B3E22173F9FD0(Entity p0, int p1)`
#[doc(alias = "_0xBA0B3E22173F9FD0")]
#[doc(alias = "N_0xBA0B3E22173F9FD0")]
#[inline]
pub fn _0xba0b3e22173f9fd0(p0: Entity, p1: i32) -> bool {
    invoke(0xBA0B3E22173F9FD0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xBA6669384FF81113` — Native ID `0xBA6669384FF81113` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBA6669384FF81113`
/// - C++ signature: `void _0xBA6669384FF81113(int p0, int p1, int p2)`
#[doc(alias = "_0xBA6669384FF81113")]
#[doc(alias = "N_0xBA6669384FF81113")]
#[inline]
pub fn _0xba6669384ff81113(p0: i32, p1: i32, p2: i32) {
    invoke(0xBA6669384FF81113, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xBEA341AD3E2DBFFF` — Native ID `0xBEA341AD3E2DBFFF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBEA341AD3E2DBFFF`
/// - C++ signature: `void _0xBEA341AD3E2DBFFF(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xBEA341AD3E2DBFFF")]
#[doc(alias = "N_0xBEA341AD3E2DBFFF")]
#[inline]
pub fn _0xbea341ad3e2dbfff(p0: Entity, p1: i32, p2: bool) {
    invoke(0xBEA341AD3E2DBFFF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xC04F27725C76C9D0` — Native ID `0xC04F27725C76C9D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC04F27725C76C9D0`
/// - C++ signature: `void _0xC04F27725C76C9D0(Entity p0, int p1, Hash p2)`
#[doc(alias = "_0xC04F27725C76C9D0")]
#[doc(alias = "N_0xC04F27725C76C9D0")]
#[inline]
pub fn _0xc04f27725c76c9d0(p0: Entity, p1: i32, p2: Hash) {
    invoke(0xC04F27725C76C9D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xC15ACC90F5FD6D94` — Native ID `0xC15ACC90F5FD6D94` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC15ACC90F5FD6D94`
/// - C++ signature: `int _0xC15ACC90F5FD6D94(int p0)`
#[doc(alias = "_0xC15ACC90F5FD6D94")]
#[doc(alias = "N_0xC15ACC90F5FD6D94")]
#[inline]
pub fn _0xc15acc90f5fd6d94(p0: i32) -> i32 {
    invoke(0xC15ACC90F5FD6D94, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xC422CF44DBFC497F` — Native ID `0xC422CF44DBFC497F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC422CF44DBFC497F`
/// - C++ signature: `BOOL _0xC422CF44DBFC497F(Entity p0)`
#[doc(alias = "_0xC422CF44DBFC497F")]
#[doc(alias = "N_0xC422CF44DBFC497F")]
#[inline]
pub fn _0xc422cf44dbfc497f(p0: Entity) -> bool {
    invoke(0xC422CF44DBFC497F, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xC6DE7361B22171E9` — Native ID `0xC6DE7361B22171E9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC6DE7361B22171E9`
/// - C++ signature: `void _0xC6DE7361B22171E9(Any p0)`
#[doc(alias = "_0xC6DE7361B22171E9")]
#[doc(alias = "N_0xC6DE7361B22171E9")]
#[inline]
pub fn _0xc6de7361b22171e9(p0: Any) {
    invoke(0xC6DE7361B22171E9, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xC77B034AD5AFFB48` — Native ID `0xC77B034AD5AFFB48` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC77B034AD5AFFB48`
/// - C++ signature: `void _0xC77B034AD5AFFB48(int p0, BOOL p1)`
#[doc(alias = "_0xC77B034AD5AFFB48")]
#[doc(alias = "N_0xC77B034AD5AFFB48")]
#[inline]
pub fn _0xc77b034ad5affb48(p0: i32, p1: bool) {
    invoke(0xC77B034AD5AFFB48, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xCA229D42023CE3E4` — Native ID `0xCA229D42023CE3E4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCA229D42023CE3E4`
/// - C++ signature: `BOOL _0xCA229D42023CE3E4(Entity p0, int p1)`
#[doc(alias = "_0xCA229D42023CE3E4")]
#[doc(alias = "N_0xCA229D42023CE3E4")]
#[inline]
pub fn _0xca229d42023ce3e4(p0: Entity, p1: i32) -> bool {
    invoke(0xCA229D42023CE3E4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xCACA84DF879BF2D4` — Native ID `0xCACA84DF879BF2D4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCACA84DF879BF2D4`
/// - C++ signature: `float _0xCACA84DF879BF2D4(int p0)`
#[doc(alias = "_0xCACA84DF879BF2D4")]
#[doc(alias = "N_0xCACA84DF879BF2D4")]
#[inline]
pub fn _0xcaca84df879bf2d4(p0: i32) -> f32 {
    invoke(0xCACA84DF879BF2D4, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xCE42637BF7010096` — Native ID `0xCE42637BF7010096` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCE42637BF7010096`
/// - C++ signature: `BOOL _0xCE42637BF7010096(Entity p0)`
#[doc(alias = "_0xCE42637BF7010096")]
#[doc(alias = "N_0xCE42637BF7010096")]
#[inline]
pub fn _0xce42637bf7010096(p0: Entity) -> bool {
    invoke(0xCE42637BF7010096, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xD03378EF82AED379` — Native ID `0xD03378EF82AED379` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD03378EF82AED379`
/// - C++ signature: `void _0xD03378EF82AED379(Entity p0, Any p1)`
#[doc(alias = "_0xD03378EF82AED379")]
#[doc(alias = "N_0xD03378EF82AED379")]
#[inline]
pub fn _0xd03378ef82aed379(p0: Entity, p1: Any) {
    invoke(0xD03378EF82AED379, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xD13F5B71C9A1B7B0` — Native ID `0xD13F5B71C9A1B7B0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD13F5B71C9A1B7B0`
/// - C++ signature: `float _0xD13F5B71C9A1B7B0(Entity p0, Entity p1)`
#[doc(alias = "_0xD13F5B71C9A1B7B0")]
#[doc(alias = "N_0xD13F5B71C9A1B7B0")]
#[inline]
pub fn _0xd13f5b71c9a1b7b0(p0: Entity, p1: Entity) -> f32 {
    invoke(0xD13F5B71C9A1B7B0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xD2E2C85DC0E3A3EA` — Native ID `0xD2E2C85DC0E3A3EA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD2E2C85DC0E3A3EA`
/// - C++ signature: `void _0xD2E2C85DC0E3A3EA(Entity p0, Any p1, BOOL p2)`
#[doc(alias = "_0xD2E2C85DC0E3A3EA")]
#[doc(alias = "N_0xD2E2C85DC0E3A3EA")]
#[inline]
pub fn _0xd2e2c85dc0e3a3ea(p0: Entity, p1: Any, p2: bool) {
    invoke(0xD2E2C85DC0E3A3EA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xD792AE61AEF08048` — Native ID `0xD792AE61AEF08048` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD792AE61AEF08048`
/// - C++ signature: `BOOL _0xD792AE61AEF08048(Entity p0, Any p1)`
#[doc(alias = "_0xD792AE61AEF08048")]
#[doc(alias = "N_0xD792AE61AEF08048")]
#[inline]
pub fn _0xd792ae61aef08048(p0: Entity, p1: Any) -> bool {
    invoke(0xD792AE61AEF08048, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xD80E589A54AFD484` — Native ID `0xD80E589A54AFD484` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD80E589A54AFD484`
/// - C++ signature: `BOOL _0xD80E589A54AFD484(int p0)`
#[doc(alias = "_0xD80E589A54AFD484")]
#[doc(alias = "N_0xD80E589A54AFD484")]
#[inline]
pub fn _0xd80e589a54afd484(p0: i32) -> bool {
    invoke(0xD80E589A54AFD484, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xDA24B7485219A805` — Native ID `0xDA24B7485219A805` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDA24B7485219A805`
/// - C++ signature: `void _0xDA24B7485219A805(Entity p0, int p1)`
#[doc(alias = "_0xDA24B7485219A805")]
#[doc(alias = "N_0xDA24B7485219A805")]
#[inline]
pub fn _0xda24b7485219a805(p0: Entity, p1: i32) {
    invoke(0xDA24B7485219A805, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xDBA0C219686F9FE8` — Native ID `0xDBA0C219686F9FE8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDBA0C219686F9FE8`
/// - C++ signature: `BOOL _0xDBA0C219686F9FE8(Entity p0)`
#[doc(alias = "_0xDBA0C219686F9FE8")]
#[doc(alias = "N_0xDBA0C219686F9FE8")]
#[inline]
pub fn _0xdba0c219686f9fe8(p0: Entity) -> bool {
    invoke(0xDBA0C219686F9FE8, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xDCBB5EDFAD546A91` — Native ID `0xDCBB5EDFAD546A91` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDCBB5EDFAD546A91`
/// - C++ signature: `void _0xDCBB5EDFAD546A91(Entity p0, int p1, int p2)`
#[doc(alias = "_0xDCBB5EDFAD546A91")]
#[doc(alias = "N_0xDCBB5EDFAD546A91")]
#[inline]
pub fn _0xdcbb5edfad546a91(p0: Entity, p1: i32, p2: i32) {
    invoke(0xDCBB5EDFAD546A91, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xE34666972583A6E1` — Native ID `0xE34666972583A6E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE34666972583A6E1`
/// - C++ signature: `void _0xE34666972583A6E1(int p0, int p1, BOOL p2)`
#[doc(alias = "_0xE34666972583A6E1")]
#[doc(alias = "N_0xE34666972583A6E1")]
#[inline]
pub fn _0xe34666972583a6e1(p0: i32, p1: i32, p2: bool) {
    invoke(0xE34666972583A6E1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xE3EDB5DDBDE4CB12` — Native ID `0xE3EDB5DDBDE4CB12` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE3EDB5DDBDE4CB12`
/// - C++ signature: `Entity _0xE3EDB5DDBDE4CB12(Entity p0, int p1, BOOL p2, int p3)`
#[doc(alias = "_0xE3EDB5DDBDE4CB12")]
#[doc(alias = "N_0xE3EDB5DDBDE4CB12")]
#[inline]
pub fn _0xe3edb5ddbde4cb12(p0: Entity, p1: i32, p2: bool, p3: i32) -> Entity {
    invoke(0xE3EDB5DDBDE4CB12, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_0xE6402D985973A366` — Native ID `0xE6402D985973A366` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE6402D985973A366`
/// - C++ signature: `void _0xE6402D985973A366(int p0, BOOL p1)`
#[doc(alias = "_0xE6402D985973A366")]
#[doc(alias = "N_0xE6402D985973A366")]
#[inline]
pub fn _0xe6402d985973a366(p0: i32, p1: bool) {
    invoke(0xE6402D985973A366, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xE77C20FCE7C8AA9F` — Native ID `0xE77C20FCE7C8AA9F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE77C20FCE7C8AA9F`
/// - C++ signature: `BOOL _0xE77C20FCE7C8AA9F()`
#[doc(alias = "_0xE77C20FCE7C8AA9F")]
#[doc(alias = "N_0xE77C20FCE7C8AA9F")]
#[inline]
pub fn _0xe77c20fce7c8aa9f() -> bool {
    invoke(0xE77C20FCE7C8AA9F, |_| {})
}

/// `ENTITY::_0xE956E86716429496` — Native ID `0xE956E86716429496` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE956E86716429496`
/// - C++ signature: `Entity _0xE956E86716429496(Entity p0)`
#[doc(alias = "_0xE956E86716429496")]
#[doc(alias = "N_0xE956E86716429496")]
#[inline]
pub fn _0xe956e86716429496(p0: Entity) -> Entity {
    invoke(0xE956E86716429496, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xECDA45FE2912BC38` — Native ID `0xECDA45FE2912BC38` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xECDA45FE2912BC38`
/// - C++ signature: `Entity _0xECDA45FE2912BC38(Entity p0)`
#[doc(alias = "_0xECDA45FE2912BC38")]
#[doc(alias = "N_0xECDA45FE2912BC38")]
#[inline]
pub fn _0xecda45fe2912bc38(p0: Entity) -> Entity {
    invoke(0xECDA45FE2912BC38, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_0xEE259D14CBC7301B` — Native ID `0xEE259D14CBC7301B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE259D14CBC7301B`
/// - C++ signature: `void _0xEE259D14CBC7301B(Entity p0, Vector3 p1, float p2, float p3, float p4, float p5, float p6)`
#[doc(alias = "_0xEE259D14CBC7301B")]
#[doc(alias = "N_0xEE259D14CBC7301B")]
#[inline]
pub fn _0xee259d14cbc7301b(p0: Entity, p1: Vector3, p2: f32, p3: f32, p4: f32, p5: f32, p6: f32) {
    invoke(0xEE259D14CBC7301B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `ENTITY::_0xF264E6DA6193AEFB` — Native ID `0xF264E6DA6193AEFB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF264E6DA6193AEFB`
/// - C++ signature: `int _0xF264E6DA6193AEFB(int p0, int p1, int p2, int p3, Any p4, Any p5)`
#[doc(alias = "_0xF264E6DA6193AEFB")]
#[doc(alias = "N_0xF264E6DA6193AEFB")]
#[inline]
pub fn _0xf264e6da6193aefb(p0: i32, p1: i32, p2: i32, p3: i32, p4: Any, p5: Any) -> i32 {
    invoke(0xF264E6DA6193AEFB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::_0xF3A1FCE55EB613D3` — Native ID `0xF3A1FCE55EB613D3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF3A1FCE55EB613D3`
/// - C++ signature: `void _0xF3A1FCE55EB613D3(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xF3A1FCE55EB613D3")]
#[doc(alias = "N_0xF3A1FCE55EB613D3")]
#[inline]
pub fn _0xf3a1fce55eb613d3(p0: Entity, p1: i32, p2: bool) {
    invoke(0xF3A1FCE55EB613D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xF3E7324A20472DA9` — Native ID `0xF3E7324A20472DA9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF3E7324A20472DA9`
/// - C++ signature: `void _0xF3E7324A20472DA9(Entity p0, int p1)`
#[doc(alias = "_0xF3E7324A20472DA9")]
#[doc(alias = "N_0xF3E7324A20472DA9")]
#[inline]
pub fn _0xf3e7324a20472da9(p0: Entity, p1: i32) {
    invoke(0xF3E7324A20472DA9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xF710FD0F34B47934` — Native ID `0xF710FD0F34B47934` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF710FD0F34B47934`
/// - C++ signature: `void _0xF710FD0F34B47934(float p0, float p1, float p2, float p3, float p4)`
#[doc(alias = "_0xF710FD0F34B47934")]
#[doc(alias = "N_0xF710FD0F34B47934")]
#[inline]
pub fn _0xf710fd0f34b47934(p0: f32, p1: f32, p2: f32, p3: f32, p4: f32) {
    invoke(0xF710FD0F34B47934, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ENTITY::_0xF8D32A3691B174F6` — Native ID `0xF8D32A3691B174F6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF8D32A3691B174F6`
/// - C++ signature: `void _0xF8D32A3691B174F6(int p0, Entity p1, float p2, BOOL p3)`
#[doc(alias = "_0xF8D32A3691B174F6")]
#[doc(alias = "N_0xF8D32A3691B174F6")]
#[inline]
pub fn _0xf8d32a3691b174f6(p0: i32, p1: Entity, p2: f32, p3: bool) {
    invoke(0xF8D32A3691B174F6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_0xF96D675C5F6AC723` — Native ID `0xF96D675C5F6AC723` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF96D675C5F6AC723`
/// - C++ signature: `void _0xF96D675C5F6AC723(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xF96D675C5F6AC723")]
#[doc(alias = "N_0xF96D675C5F6AC723")]
#[inline]
pub fn _0xf96d675c5f6ac723(p0: Entity, p1: i32, p2: bool) {
    invoke(0xF96D675C5F6AC723, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_0xFA37CC1E975D99EE` — Native ID `0xFA37CC1E975D99EE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFA37CC1E975D99EE`
/// - C++ signature: `void _0xFA37CC1E975D99EE(Entity p0, BOOL p1)`
#[doc(alias = "_0xFA37CC1E975D99EE")]
#[doc(alias = "N_0xFA37CC1E975D99EE")]
#[inline]
pub fn _0xfa37cc1e975d99ee(p0: Entity, p1: bool) {
    invoke(0xFA37CC1E975D99EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_0xFB43FED3F2BB8213` — Native ID `0xFB43FED3F2BB8213` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFB43FED3F2BB8213`
/// - C++ signature: `void _0xFB43FED3F2BB8213(Any p0)`
#[doc(alias = "_0xFB43FED3F2BB8213")]
#[doc(alias = "N_0xFB43FED3F2BB8213")]
#[inline]
pub fn _0xfb43fed3f2bb8213(p0: Any) {
    invoke(0xFB43FED3F2BB8213, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_ADD_ENTITY_TRACKING_TRAILS` — Native ID `0xAFC7210CE526DD54` (`guide`).
///
/// - FiveM Lua alias: `_AddEntityTrackingTrails`
/// - C++ signature: `void _ADD_ENTITY_TRACKING_TRAILS(Entity p0)`
#[doc(alias = "_ADD_ENTITY_TRACKING_TRAILS")]
#[doc(alias = "_AddEntityTrackingTrails")]
#[inline]
pub fn _add_entity_tracking_trails(p0: Entity) {
    invoke(0xAFC7210CE526DD54, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_CREATE_FOOTPATH_TRAIL` — Native ID `0xCDE1A593D6456087` (`guide`).
///
/// - FiveM Lua alias: `_CreateFootpathTrail`
/// - C++ signature: `BOOL _CREATE_FOOTPATH_TRAIL(Entity p0, int p1, BOOL p2, float p3, float p4, BOOL p5, float p6, float p7, float p8, float p9, BOOL p10, BOOL p11)`
#[doc(alias = "_CREATE_FOOTPATH_TRAIL")]
#[doc(alias = "_CreateFootpathTrail")]
#[inline]
pub fn _create_footpath_trail(p0: Entity, p1: i32, p2: bool, p3: f32, p4: f32, p5: bool, p6: f32, p7: f32, p8: f32, p9: f32, p10: bool, p11: bool) -> bool {
    invoke(0xCDE1A593D6456087, |args| {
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

/// `ENTITY::_DELETE_CARRIABLE` — Native ID `0x50E65678F2F24D49` (`guide`).
///
/// - FiveM Lua alias: `_DeleteCarriable`
/// - C++ signature: `void _DELETE_CARRIABLE(Any p0)`
#[doc(alias = "_DELETE_CARRIABLE")]
#[doc(alias = "_DeleteCarriable")]
#[inline]
pub fn _delete_carriable(p0: Any) {
    invoke(0x50E65678F2F24D49, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_DOES_THREAD_OWN_THIS_ENTITY` — Native ID `0xF272CA4D7752933E` (`guide`).
///
/// - FiveM Lua alias: `_DoesThreadOwnThisEntity`
/// - C++ signature: `BOOL _DOES_THREAD_OWN_THIS_ENTITY(Entity p0)`
#[doc(alias = "_DOES_THREAD_OWN_THIS_ENTITY")]
#[doc(alias = "_DoesThreadOwnThisEntity")]
#[inline]
pub fn _does_thread_own_this_entity(p0: Entity) -> bool {
    invoke(0xF272CA4D7752933E, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_FIND_ENTITY_LOOTING_PED` — Native ID `0x3197B0F710D26128` (`guide`).
///
/// - FiveM Lua alias: `_FindEntityLootingPed`
/// - C++ signature: `Entity _FIND_ENTITY_LOOTING_PED(Entity p0)`
#[doc(alias = "_FIND_ENTITY_LOOTING_PED")]
#[doc(alias = "_FindEntityLootingPed")]
#[inline]
pub fn _find_entity_looting_ped(p0: Entity) -> Entity {
    invoke(0x3197B0F710D26128, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_GET_COLLISION_INTENSITY` — Native ID `0x9DDC7D7B92A7E980` (`guide`).
///
/// - FiveM Lua alias: `_GetCollisionIntensity`
/// - C++ signature: `float _GET_COLLISION_INTENSITY(Entity p0)`
#[doc(alias = "_GET_COLLISION_INTENSITY")]
#[doc(alias = "_GetCollisionIntensity")]
#[inline]
pub fn _get_collision_intensity(p0: Entity) -> f32 {
    invoke(0x9DDC7D7B92A7E980, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_GET_ENTITIES_IN_VOLUME` — Native ID `0xD0BFF476779E8E5E` (`guide`).
///
/// - FiveM Lua alias: `_GetEntitiesInVolume`
/// - C++ signature: `int _GET_ENTITIES_IN_VOLUME(int p0, int p1, int p2)`
#[doc(alias = "_GET_ENTITIES_IN_VOLUME")]
#[doc(alias = "_GetEntitiesInVolume")]
#[inline]
pub fn _get_entities_in_volume(p0: i32, p1: i32, p2: i32) -> i32 {
    invoke(0xD0BFF476779E8E5E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_GET_ENTITIES_NEAR_POINT` — Native ID `0xF9ACE1E1A64A83B4` (`guide`).
///
/// - FiveM Lua alias: `_GetEntitiesNearPoint`
/// - C++ signature: `int _GET_ENTITIES_NEAR_POINT(Vector3 p0, float p1, int p2, int p3)`
#[doc(alias = "_GET_ENTITIES_NEAR_POINT")]
#[doc(alias = "_GetEntitiesNearPoint")]
#[inline]
pub fn _get_entities_near_point(p0: Vector3, p1: f32, p2: i32, p3: i32) -> i32 {
    invoke(0xF9ACE1E1A64A83B4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_GET_ENTITY_CARRYING_FLAG` — Native ID `0x87A9219D7F7F889B` (`guide`).
///
/// - FiveM Lua alias: `_GetEntityCarryingFlag`
/// - C++ signature: `BOOL _GET_ENTITY_CARRYING_FLAG(Entity p0, int p1)`
#[doc(alias = "_GET_ENTITY_CARRYING_FLAG")]
#[doc(alias = "_GetEntityCarryingFlag")]
#[inline]
pub fn _get_entity_carrying_flag(p0: Entity, p1: i32) -> bool {
    invoke(0x87A9219D7F7F889B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_GET_ENTITY_FORWARD_VECTOR_YX` — Native ID `0x7704EFEB6CA5CF55` (`guide`).
///
/// - FiveM Lua alias: `_GetEntityForwardVectorYx`
/// - C++ signature: `Vector3 _GET_ENTITY_FORWARD_VECTOR_YX(Vector3 p0)`
#[doc(alias = "_GET_ENTITY_FORWARD_VECTOR_YX")]
#[doc(alias = "_GetEntityForwardVectorYx")]
#[inline]
pub fn _get_entity_forward_vector_yx(p0: Vector3) -> Vector3 {
    invoke(0x7704EFEB6CA5CF55, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_GET_ENTITY_WORLD_POSITION_OF_DIMENSIONS` — Native ID `0xE85EAEBA0C025659` (`guide`).
///
/// - FiveM Lua alias: `_GetEntityWorldPositionOfDimensions`
/// - C++ signature: `void _GET_ENTITY_WORLD_POSITION_OF_DIMENSIONS(Vector3 p0, Any p1, Any p2)`
#[doc(alias = "_GET_ENTITY_WORLD_POSITION_OF_DIMENSIONS")]
#[doc(alias = "_GetEntityWorldPositionOfDimensions")]
#[inline]
pub fn _get_entity_world_position_of_dimensions(p0: Vector3, p1: Any, p2: Any) {
    invoke(0xE85EAEBA0C025659, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_GET_HEADING_OF_ENTITY_BONE` — Native ID `0x8D09B8C0C54C5889` (`guide`).
///
/// - FiveM Lua alias: `_GetHeadingOfEntityBone`
/// - C++ signature: `Vector3 _GET_HEADING_OF_ENTITY_BONE(Entity p0, int p1, BOOL p2, int p3)`
#[doc(alias = "_GET_HEADING_OF_ENTITY_BONE")]
#[doc(alias = "_GetHeadingOfEntityBone")]
#[inline]
pub fn _get_heading_of_entity_bone(p0: Entity, p1: i32, p2: bool, p3: i32) -> Vector3 {
    invoke(0x8D09B8C0C54C5889, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_GET_IS_BIRD` — Native ID `0x9ED3B6563CB95AB9` (`guide`).
///
/// - FiveM Lua alias: `_GetIsBird`
/// - C++ signature: `BOOL _GET_IS_BIRD(Entity p0)`
#[doc(alias = "_GET_IS_BIRD")]
#[doc(alias = "_GetIsBird")]
#[inline]
pub fn _get_is_bird(p0: Entity) -> bool {
    invoke(0x9ED3B6563CB95AB9, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_GET_OPTIMAL_CARRY_CONFIG` — Native ID `0x1B73B694CB0FF758` (`guide`).
///
/// - FiveM Lua alias: `_GetOptimalCarryConfig`
/// - C++ signature: `Hash _GET_OPTIMAL_CARRY_CONFIG(Entity p0, int p1)`
#[doc(alias = "_GET_OPTIMAL_CARRY_CONFIG")]
#[doc(alias = "_GetOptimalCarryConfig")]
#[inline]
pub fn _get_optimal_carry_config(p0: Entity, p1: i32) -> Hash {
    invoke(0x1B73B694CB0FF758, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_GET_PINNED_MAP_ENTITY` — Native ID `0x447C2625B8CA1D5B` (`guide`).
///
/// - FiveM Lua alias: `_GetPinnedMapEntity`
/// - C++ signature: `Entity _GET_PINNED_MAP_ENTITY(int p0)`
#[doc(alias = "_GET_PINNED_MAP_ENTITY")]
#[doc(alias = "_GetPinnedMapEntity")]
#[inline]
pub fn _get_pinned_map_entity(p0: i32) -> Entity {
    invoke(0x447C2625B8CA1D5B, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_IS_ENTITY_FROZEN` — Native ID `0xA848BFF0F7C2B682` (`guide`).
///
/// - FiveM Lua alias: `_IsEntityFrozen`
/// - C++ signature: `BOOL _IS_ENTITY_FROZEN(Entity p0)`
#[doc(alias = "_IS_ENTITY_FROZEN")]
#[doc(alias = "_IsEntityFrozen")]
#[inline]
pub fn _is_entity_frozen(p0: Entity) -> bool {
    invoke(0xA848BFF0F7C2B682, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_IS_ENTITY_FULLY_LOOTED` — Native ID `0xFD17A8A9721BE166` (`guide`).
///
/// - FiveM Lua alias: `_IsEntityFullyLooted`
/// - C++ signature: `BOOL _IS_ENTITY_FULLY_LOOTED(Entity p0)`
#[doc(alias = "_IS_ENTITY_FULLY_LOOTED")]
#[doc(alias = "_IsEntityFullyLooted")]
#[inline]
pub fn _is_entity_fully_looted(p0: Entity) -> bool {
    invoke(0xFD17A8A9721BE166, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_IS_ENTITY_ON_TRAIN_TRACK` — Native ID `0x4B42F2AA7A8534F5` (`guide`).
///
/// - FiveM Lua alias: `_IsEntityOnTrainTrack`
/// - C++ signature: `BOOL _IS_ENTITY_ON_TRAIN_TRACK(Entity p0)`
#[doc(alias = "_IS_ENTITY_ON_TRAIN_TRACK")]
#[doc(alias = "_IsEntityOnTrainTrack")]
#[inline]
pub fn _is_entity_on_train_track(p0: Entity) -> bool {
    invoke(0x4B42F2AA7A8534F5, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_IS_TRACKED_ENTITY_VISIBLE` — Native ID `0xD043456D3733248E` (`guide`).
///
/// - FiveM Lua alias: `_IsTrackedEntityVisible`
/// - C++ signature: `BOOL _IS_TRACKED_ENTITY_VISIBLE(Entity p0)`
#[doc(alias = "_IS_TRACKED_ENTITY_VISIBLE")]
#[doc(alias = "_IsTrackedEntityVisible")]
#[inline]
pub fn _is_tracked_entity_visible(p0: Entity) -> bool {
    invoke(0xD043456D3733248E, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_PIN_MAP_ENTITY` — Native ID `0xBD3E412C555348BB` (`guide`).
///
/// - FiveM Lua alias: `_PinMapEntity`
/// - C++ signature: `int _PIN_MAP_ENTITY(Entity p0)`
#[doc(alias = "_PIN_MAP_ENTITY")]
#[doc(alias = "_PinMapEntity")]
#[inline]
pub fn _pin_map_entity(p0: Entity) -> i32 {
    invoke(0xBD3E412C555348BB, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_REQUEST_ENTITY_VISIBILITY_TRACKING` — Native ID `0xC5B54E29C0F739E9` (`guide`).
///
/// - FiveM Lua alias: `_RequestEntityVisibilityTracking`
/// - C++ signature: `void _REQUEST_ENTITY_VISIBILITY_TRACKING(Entity p0)`
#[doc(alias = "_REQUEST_ENTITY_VISIBILITY_TRACKING")]
#[doc(alias = "_RequestEntityVisibilityTracking")]
#[inline]
pub fn _request_entity_visibility_tracking(p0: Entity) {
    invoke(0xC5B54E29C0F739E9, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_SET_CARRIABLE_PICKUP_LIGHT` — Native ID `0x2142081B5B71B7FE` (`guide`).
///
/// - FiveM Lua alias: `_SetCarriablePickupLight`
/// - C++ signature: `void _SET_CARRIABLE_PICKUP_LIGHT(Entity p0, BOOL p1)`
#[doc(alias = "_SET_CARRIABLE_PICKUP_LIGHT")]
#[doc(alias = "_SetCarriablePickupLight")]
#[inline]
pub fn _set_carriable_pickup_light(p0: Entity, p1: bool) {
    invoke(0x2142081B5B71B7FE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_SET_ENTITY_CARRYING_FLAG` — Native ID `0x30B8EEA2E700CEEF` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityCarryingFlag`
/// - C++ signature: `void _SET_ENTITY_CARRYING_FLAG(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_SET_ENTITY_CARRYING_FLAG")]
#[doc(alias = "_SetEntityCarryingFlag")]
#[inline]
pub fn _set_entity_carrying_flag(p0: Entity, p1: i32, p2: bool) {
    invoke(0x30B8EEA2E700CEEF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_SET_ENTITY_COORDS_AND_HEADING` — Native ID `0x41ED1695DFC41002` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityCoordsAndHeading`
/// - C++ signature: `void _SET_ENTITY_COORDS_AND_HEADING(Entity p0, Vector3 p1, float p2, BOOL p3, BOOL p4, float p5)`
#[doc(alias = "_SET_ENTITY_COORDS_AND_HEADING")]
#[doc(alias = "_SetEntityCoordsAndHeading")]
#[inline]
pub fn _set_entity_coords_and_heading(p0: Entity, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: f32) {
    invoke(0x41ED1695DFC41002, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::_SET_ENTITY_COORDS_AND_HEADING_NO_OFFSET` — Native ID `0xA3DF0FC3F6E71CA9` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityCoordsAndHeadingNoOffset`
/// - C++ signature: `void _SET_ENTITY_COORDS_AND_HEADING_NO_OFFSET(Entity p0, Vector3 p1, float p2, BOOL p3, BOOL p4, float p5)`
#[doc(alias = "_SET_ENTITY_COORDS_AND_HEADING_NO_OFFSET")]
#[doc(alias = "_SetEntityCoordsAndHeadingNoOffset")]
#[inline]
pub fn _set_entity_coords_and_heading_no_offset(p0: Entity, p1: Vector3, p2: f32, p3: bool, p4: bool, p5: f32) {
    invoke(0xA3DF0FC3F6E71CA9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ENTITY::_SET_ENTITY_DISABLE_FIRE` — Native ID `0x9D8C4DD8A91F8CA2` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityDisableFire`
/// - C++ signature: `void _SET_ENTITY_DISABLE_FIRE(Entity p0, BOOL p1)`
#[doc(alias = "_SET_ENTITY_DISABLE_FIRE")]
#[doc(alias = "_SetEntityDisableFire")]
#[inline]
pub fn _set_entity_disable_fire(p0: Entity, p1: bool) {
    invoke(0x9D8C4DD8A91F8CA2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_SET_ENTITY_FADE_IN` — Native ID `0xBBFB173656E19306` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityFadeIn`
/// - C++ signature: `void _SET_ENTITY_FADE_IN(Entity p0)`
#[doc(alias = "_SET_ENTITY_FADE_IN")]
#[doc(alias = "_SetEntityFadeIn")]
#[inline]
pub fn _set_entity_fade_in(p0: Entity) {
    invoke(0xBBFB173656E19306, |args| {
        push_arg(args, &p0);
    })
}

/// `ENTITY::_SET_ENTITY_FULLY_LOOTED` — Native ID `0x700167729430A0C2` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityFullyLooted`
/// - C++ signature: `void _SET_ENTITY_FULLY_LOOTED(Entity p0, BOOL p1)`
#[doc(alias = "_SET_ENTITY_FULLY_LOOTED")]
#[doc(alias = "_SetEntityFullyLooted")]
#[inline]
pub fn _set_entity_fully_looted(p0: Entity, p1: bool) {
    invoke(0x700167729430A0C2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_SET_ENTITY_LIGHTS_ENABLED` — Native ID `0xE2F865451423ED79` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityLightsEnabled`
/// - C++ signature: `void _SET_ENTITY_LIGHTS_ENABLED(Entity p0, BOOL p1)`
#[doc(alias = "_SET_ENTITY_LIGHTS_ENABLED")]
#[doc(alias = "_SetEntityLightsEnabled")]
#[inline]
pub fn _set_entity_lights_enabled(p0: Entity, p1: bool) {
    invoke(0xE2F865451423ED79, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_SET_ENTITY_LOCKON_POINT_OFFSET` — Native ID `0x46014ACA5080CF66` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityLockonPointOffset`
/// - C++ signature: `void _SET_ENTITY_LOCKON_POINT_OFFSET(Entity p0, Vector3 p1)`
#[doc(alias = "_SET_ENTITY_LOCKON_POINT_OFFSET")]
#[doc(alias = "_SetEntityLockonPointOffset")]
#[inline]
pub fn _set_entity_lockon_point_offset(p0: Entity, p1: Vector3) {
    invoke(0x46014ACA5080CF66, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ENTITY::_SET_ENTITY_ROTATION_PARALLEL_TO_LINE` — Native ID `0xAC03F3022BA44764` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityRotationParallelToLine`
/// - C++ signature: `void _SET_ENTITY_ROTATION_PARALLEL_TO_LINE(Entity p0, Vector3 p1, Vector3 p2, BOOL p3)`
#[doc(alias = "_SET_ENTITY_ROTATION_PARALLEL_TO_LINE")]
#[doc(alias = "_SetEntityRotationParallelToLine")]
#[inline]
pub fn _set_entity_rotation_parallel_to_line(p0: Entity, p1: Vector3, p2: Vector3, p3: bool) {
    invoke(0xAC03F3022BA44764, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_SET_ENTITY_THREAT_TIER` — Native ID `0x734164F8B4BC9453` (`guide`).
///
/// - FiveM Lua alias: `_SetEntityThreatTier`
/// - C++ signature: `void _SET_ENTITY_THREAT_TIER(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_SET_ENTITY_THREAT_TIER")]
#[doc(alias = "_SetEntityThreatTier")]
#[inline]
pub fn _set_entity_threat_tier(p0: Entity, p1: i32, p2: bool) {
    invoke(0x734164F8B4BC9453, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ENTITY::_SET_MATERIAL_FILL_LEVEL_FOR_ENTITY` — Native ID `0x4D610E569969AA00` (`guide`).
///
/// - FiveM Lua alias: `_SetMaterialFillLevelForEntity`
/// - C++ signature: `void _SET_MATERIAL_FILL_LEVEL_FOR_ENTITY(Entity p0, int p1, int p2, float p3)`
#[doc(alias = "_SET_MATERIAL_FILL_LEVEL_FOR_ENTITY")]
#[doc(alias = "_SetMaterialFillLevelForEntity")]
#[inline]
pub fn _set_material_fill_level_for_entity(p0: Entity, p1: i32, p2: i32, p3: f32) {
    invoke(0x4D610E569969AA00, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ENTITY::_UNPIN_MAP_ENTITY` — Native ID `0xC812A8A62D46387A` (`guide`).
///
/// - FiveM Lua alias: `_UnpinMapEntity`
/// - C++ signature: `void _UNPIN_MAP_ENTITY(int p0)`
#[doc(alias = "_UNPIN_MAP_ENTITY")]
#[doc(alias = "_UnpinMapEntity")]
#[inline]
pub fn _unpin_map_entity(p0: i32) {
    invoke(0xC812A8A62D46387A, |args| {
        push_arg(args, &p0);
    })
}
