//! GTA VI `OBJECT` native functions (103 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `OBJECT::BLOCK_PICKUP_FROM_PLAYER_COLLECTION` — Native ID `0x8F449242470AF9DF` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `BlockPickupFromPlayerCollection`
/// - C++ signature: `void BLOCK_PICKUP_FROM_PLAYER_COLLECTION(Entity p0, BOOL p1)`
#[doc(alias = "BLOCK_PICKUP_FROM_PLAYER_COLLECTION")]
#[doc(alias = "BlockPickupFromPlayerCollection")]
#[inline]
pub fn block_pickup_from_player_collection(p0: Entity, p1: bool) {
    invoke(0x8F449242470AF9DF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::CREATE_PICKUP` — Native ID `0xC22A05A7045F73AF` (`corroborated`).
///
/// - FiveM Lua alias: `CreatePickup`
/// - C++ signature: `Entity CREATE_PICKUP(Hash p0, Vector3 p1, Hash p2, int p3, BOOL p4, Hash p5, int p6, float p7, Entity p8, int p9)`
#[doc(alias = "CREATE_PICKUP")]
#[doc(alias = "CreatePickup")]
#[inline]
pub fn create_pickup(p0: Hash, p1: Vector3, p2: Hash, p3: i32, p4: bool, p5: Hash, p6: i32, p7: f32, p8: Entity, p9: i32) -> Entity {
    invoke(0xC22A05A7045F73AF, |args| {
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

/// `OBJECT::DELETE_OBJECT` — Native ID `0x78DD3D9C6CE6EBD9` (`corroborated`).
///
/// - FiveM Lua alias: `DeleteObject`
/// - C++ signature: `void DELETE_OBJECT(Any p0)`
#[doc(alias = "DELETE_OBJECT")]
#[doc(alias = "DeleteObject")]
#[inline]
pub fn delete_object(p0: Any) {
    invoke(0x78DD3D9C6CE6EBD9, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::DOES_OBJECT_OF_TYPE_EXIST_AT_COORDS` — Native ID `0x0BE8DEC0405B71D0` (`corroborated`).
///
/// - FiveM Lua alias: `DoesObjectOfTypeExistAtCoords`
/// - C++ signature: `BOOL DOES_OBJECT_OF_TYPE_EXIST_AT_COORDS(Vector3 p0, float p1, Hash p2, BOOL p3)`
#[doc(alias = "DOES_OBJECT_OF_TYPE_EXIST_AT_COORDS")]
#[doc(alias = "DoesObjectOfTypeExistAtCoords")]
#[inline]
pub fn does_object_of_type_exist_at_coords(p0: Vector3, p1: f32, p2: Hash, p3: bool) -> bool {
    invoke(0x0BE8DEC0405B71D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `OBJECT::DOES_PICKUP_EXIST` — Native ID `0x52BF8B2E503E358A` (`corroborated`).
///
/// - FiveM Lua alias: `DoesPickupExist`
/// - C++ signature: `BOOL DOES_PICKUP_EXIST(Entity p0)`
#[doc(alias = "DOES_PICKUP_EXIST")]
#[doc(alias = "DoesPickupExist")]
#[inline]
pub fn does_pickup_exist(p0: Entity) -> bool {
    invoke(0x52BF8B2E503E358A, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::DOES_PICKUP_OBJECT_EXIST` — Native ID `0x0825515C26104924` (`corroborated`).
///
/// - FiveM Lua alias: `DoesPickupObjectExist`
/// - C++ signature: `BOOL DOES_PICKUP_OBJECT_EXIST(Entity p0)`
#[doc(alias = "DOES_PICKUP_OBJECT_EXIST")]
#[doc(alias = "DoesPickupObjectExist")]
#[inline]
pub fn does_pickup_object_exist(p0: Entity) -> bool {
    invoke(0x0825515C26104924, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::DOOR_SYSTEM_GET_IS_PHYSICS_LOADED` — Native ID `0x03F702CB2068322B` (`corroborated`).
///
/// - FiveM Lua alias: `DoorSystemGetIsPhysicsLoaded`
/// - C++ signature: `BOOL DOOR_SYSTEM_GET_IS_PHYSICS_LOADED(Any p0)`
#[doc(alias = "DOOR_SYSTEM_GET_IS_PHYSICS_LOADED")]
#[doc(alias = "DoorSystemGetIsPhysicsLoaded")]
#[inline]
pub fn door_system_get_is_physics_loaded(p0: Any) -> bool {
    invoke(0x03F702CB2068322B, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::FIX_OBJECT_FRAGMENT` — Native ID `0xB83742EA063E97EC` (`corroborated`).
///
/// - FiveM Lua alias: `FixObjectFragment`
/// - C++ signature: `void FIX_OBJECT_FRAGMENT(Entity p0)`
#[doc(alias = "FIX_OBJECT_FRAGMENT")]
#[doc(alias = "FixObjectFragment")]
#[inline]
pub fn fix_object_fragment(p0: Entity) {
    invoke(0xB83742EA063E97EC, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::GET_CLOSEST_OBJECT_OF_TYPE` — Native ID `0xB6C9BC961EBC05DD` (`corroborated`).
///
/// - FiveM Lua alias: `GetClosestObjectOfType`
/// - C++ signature: `Entity GET_CLOSEST_OBJECT_OF_TYPE(Entity p0, float p1, Hash p2, BOOL p3, BOOL p4, BOOL p5)`
#[doc(alias = "GET_CLOSEST_OBJECT_OF_TYPE")]
#[doc(alias = "GetClosestObjectOfType")]
#[inline]
pub fn get_closest_object_of_type(p0: Entity, p1: f32, p2: Hash, p3: bool, p4: bool, p5: bool) -> Entity {
    invoke(0xB6C9BC961EBC05DD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `OBJECT::GET_OBJECT_FRAGMENT_DAMAGE_HEALTH` — Native ID `0x6472FA69490402F8` (`corroborated`).
///
/// - FiveM Lua alias: `GetObjectFragmentDamageHealth`
/// - C++ signature: `float GET_OBJECT_FRAGMENT_DAMAGE_HEALTH(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "GET_OBJECT_FRAGMENT_DAMAGE_HEALTH")]
#[doc(alias = "GetObjectFragmentDamageHealth")]
#[inline]
pub fn get_object_fragment_damage_health(p0: Entity, p1: bool, p2: bool) -> f32 {
    invoke(0x6472FA69490402F8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::GET_OBJECT_TINT_INDEX` — Native ID `0x04745BDC452B1AF1` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetObjectTintIndex`
/// - C++ signature: `int GET_OBJECT_TINT_INDEX(Entity p0)`
#[doc(alias = "GET_OBJECT_TINT_INDEX")]
#[doc(alias = "GetObjectTintIndex")]
#[inline]
pub fn get_object_tint_index(p0: Entity) -> i32 {
    invoke(0x04745BDC452B1AF1, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::GET_OFFSET_FROM_COORD_AND_HEADING_IN_WORLD_COORDS` — Native ID `0x1FCA5ECCE9C1DAD2` (`corroborated`).
///
/// - FiveM Lua alias: `GetOffsetFromCoordAndHeadingInWorldCoords`
/// - C++ signature: `Vector3 GET_OFFSET_FROM_COORD_AND_HEADING_IN_WORLD_COORDS(Vector3 p0, float p1, Vector3 p2)`
#[doc(alias = "GET_OFFSET_FROM_COORD_AND_HEADING_IN_WORLD_COORDS")]
#[doc(alias = "GetOffsetFromCoordAndHeadingInWorldCoords")]
#[inline]
pub fn get_offset_from_coord_and_heading_in_world_coords(p0: Vector3, p1: f32, p2: Vector3) -> Vector3 {
    invoke(0x1FCA5ECCE9C1DAD2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::GET_PICKUP_OBJECT` — Native ID `0x9CF4DA51AF6643AA` (`corroborated`).
///
/// - FiveM Lua alias: `GetPickupObject`
/// - C++ signature: `Entity GET_PICKUP_OBJECT(Entity p0)`
#[doc(alias = "GET_PICKUP_OBJECT")]
#[doc(alias = "GetPickupObject")]
#[inline]
pub fn get_pickup_object(p0: Entity) -> Entity {
    invoke(0x9CF4DA51AF6643AA, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::HAS_OBJECT_BEEN_BROKEN` — Native ID `0xB633BC1D754048F3` (`corroborated`).
///
/// - FiveM Lua alias: `HasObjectBeenBroken`
/// - C++ signature: `BOOL HAS_OBJECT_BEEN_BROKEN(Entity p0, BOOL p1)`
#[doc(alias = "HAS_OBJECT_BEEN_BROKEN")]
#[doc(alias = "HasObjectBeenBroken")]
#[inline]
pub fn has_object_been_broken(p0: Entity, p1: bool) -> bool {
    invoke(0xB633BC1D754048F3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::HIDE_PORTABLE_PICKUP_WHEN_DETACHED` — Native ID `0x832176EF02C98921` (`inferred-medium`).
///
/// - FiveM Lua alias: `HidePortablePickupWhenDetached`
/// - C++ signature: `void HIDE_PORTABLE_PICKUP_WHEN_DETACHED(Entity p0, BOOL p1)`
#[doc(alias = "HIDE_PORTABLE_PICKUP_WHEN_DETACHED")]
#[doc(alias = "HidePortablePickupWhenDetached")]
#[inline]
pub fn hide_portable_pickup_when_detached(p0: Entity, p1: bool) {
    invoke(0x832176EF02C98921, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::IS_DOOR_CLOSED` — Native ID `0xEEBA5EB63ACE1175` (`corroborated`).
///
/// - FiveM Lua alias: `IsDoorClosed`
/// - C++ signature: `BOOL IS_DOOR_CLOSED(Hash p0)`
#[doc(alias = "IS_DOOR_CLOSED")]
#[doc(alias = "IsDoorClosed")]
#[inline]
pub fn is_door_closed(p0: Hash) -> bool {
    invoke(0xEEBA5EB63ACE1175, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::IS_POINT_IN_ANGLED_AREA` — Native ID `0x77C1B37ED58F4517` (`corroborated`).
///
/// - FiveM Lua alias: `IsPointInAngledArea`
/// - C++ signature: `BOOL IS_POINT_IN_ANGLED_AREA(Entity p0, Vector3 p1, Vector3 p2, float p3, BOOL p4, BOOL p5)`
#[doc(alias = "IS_POINT_IN_ANGLED_AREA")]
#[doc(alias = "IsPointInAngledArea")]
#[inline]
pub fn is_point_in_angled_area(p0: Entity, p1: Vector3, p2: Vector3, p3: f32, p4: bool, p5: bool) -> bool {
    invoke(0x77C1B37ED58F4517, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `OBJECT::ONLY_CLEAN_UP_OBJECT_WHEN_OUT_OF_RANGE` — Native ID `0x0E606D855241B7F6` (`corroborated`).
///
/// - FiveM Lua alias: `OnlyCleanUpObjectWhenOutOfRange`
/// - C++ signature: `void ONLY_CLEAN_UP_OBJECT_WHEN_OUT_OF_RANGE(Entity p0)`
#[doc(alias = "ONLY_CLEAN_UP_OBJECT_WHEN_OUT_OF_RANGE")]
#[doc(alias = "OnlyCleanUpObjectWhenOutOfRange")]
#[inline]
pub fn only_clean_up_object_when_out_of_range(p0: Entity) {
    invoke(0x0E606D855241B7F6, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::PLACE_OBJECT_ON_GROUND_PROPERLY` — Native ID `0x11DF055CA757AF15` (`corroborated`).
///
/// - FiveM Lua alias: `PlaceObjectOnGroundProperly`
/// - C++ signature: `BOOL PLACE_OBJECT_ON_GROUND_PROPERLY(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "PLACE_OBJECT_ON_GROUND_PROPERLY")]
#[doc(alias = "PlaceObjectOnGroundProperly")]
#[inline]
pub fn place_object_on_ground_properly(p0: Entity, p1: bool, p2: bool) -> bool {
    invoke(0x11DF055CA757AF15, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::PREVENT_COLLECTION_OF_PORTABLE_PICKUP` — Native ID `0x91D6BFDC6D5104A0` (`corroborated`).
///
/// - FiveM Lua alias: `PreventCollectionOfPortablePickup`
/// - C++ signature: `void PREVENT_COLLECTION_OF_PORTABLE_PICKUP(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "PREVENT_COLLECTION_OF_PORTABLE_PICKUP")]
#[doc(alias = "PreventCollectionOfPortablePickup")]
#[inline]
pub fn prevent_collection_of_portable_pickup(p0: Entity, p1: bool, p2: bool) {
    invoke(0x91D6BFDC6D5104A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::REMOVE_OBJECT_HIGH_DETAIL_MODEL` — Native ID `0x9C50EA5369F459D8` (`inferred-medium`).
///
/// - FiveM Lua alias: `RemoveObjectHighDetailModel`
/// - C++ signature: `void REMOVE_OBJECT_HIGH_DETAIL_MODEL(Any p0)`
#[doc(alias = "REMOVE_OBJECT_HIGH_DETAIL_MODEL")]
#[doc(alias = "RemoveObjectHighDetailModel")]
#[inline]
pub fn remove_object_high_detail_model(p0: Any) {
    invoke(0x9C50EA5369F459D8, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::REMOVE_PICKUP` — Native ID `0x5132D54DCD772753` (`corroborated`).
///
/// - FiveM Lua alias: `RemovePickup`
/// - C++ signature: `void REMOVE_PICKUP(Entity p0)`
#[doc(alias = "REMOVE_PICKUP")]
#[doc(alias = "RemovePickup")]
#[inline]
pub fn remove_pickup(p0: Entity) {
    invoke(0x5132D54DCD772753, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::SET_ACTIVATE_OBJECT_PHYSICS_AS_SOON_AS_IT_IS_UNFROZEN` — Native ID `0x106F150ABF9EC807` (`corroborated`).
///
/// - FiveM Lua alias: `SetActivateObjectPhysicsAsSoonAsItIsUnfrozen`
/// - C++ signature: `void SET_ACTIVATE_OBJECT_PHYSICS_AS_SOON_AS_IT_IS_UNFROZEN(Entity p0, BOOL p1)`
#[doc(alias = "SET_ACTIVATE_OBJECT_PHYSICS_AS_SOON_AS_IT_IS_UNFROZEN")]
#[doc(alias = "SetActivateObjectPhysicsAsSoonAsItIsUnfrozen")]
#[inline]
pub fn set_activate_object_physics_as_soon_as_it_is_unfrozen(p0: Entity, p1: bool) {
    invoke(0x106F150ABF9EC807, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_CUTSCENES_WEAPON_FLASHLIGHT_ON_THIS_FRAME` — Native ID `0xE5A04550431A6AC8` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetCutscenesWeaponFlashlightOnThisFrame`
/// - C++ signature: `void SET_CUTSCENES_WEAPON_FLASHLIGHT_ON_THIS_FRAME(Entity p0, BOOL p1)`
#[doc(alias = "SET_CUTSCENES_WEAPON_FLASHLIGHT_ON_THIS_FRAME")]
#[doc(alias = "SetCutscenesWeaponFlashlightOnThisFrame")]
#[inline]
pub fn set_cutscenes_weapon_flashlight_on_this_frame(p0: Entity, p1: bool) {
    invoke(0xE5A04550431A6AC8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_FORCE_OBJECT_THIS_FRAME` — Native ID `0x791B61620AC7F7E6` (`corroborated`).
///
/// - FiveM Lua alias: `SetForceObjectThisFrame`
/// - C++ signature: `void SET_FORCE_OBJECT_THIS_FRAME(Vector3 p0, float p1)`
#[doc(alias = "SET_FORCE_OBJECT_THIS_FRAME")]
#[doc(alias = "SetForceObjectThisFrame")]
#[inline]
pub fn set_force_object_this_frame(p0: Vector3, p1: f32) {
    invoke(0x791B61620AC7F7E6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_OBJECT_ALLOW_LOW_LOD_BUOYANCY` — Native ID `0x34C22E2DB27629F8` (`corroborated`).
///
/// - FiveM Lua alias: `SetObjectAllowLowLodBuoyancy`
/// - C++ signature: `void SET_OBJECT_ALLOW_LOW_LOD_BUOYANCY(Entity p0, BOOL p1)`
#[doc(alias = "SET_OBJECT_ALLOW_LOW_LOD_BUOYANCY")]
#[doc(alias = "SetObjectAllowLowLodBuoyancy")]
#[inline]
pub fn set_object_allow_low_lod_buoyancy(p0: Entity, p1: bool) {
    invoke(0x34C22E2DB27629F8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_OBJECT_FORCE_VEHICLES_TO_AVOID` — Native ID `0x309B4C55880CC0D3` (`corroborated`).
///
/// - FiveM Lua alias: `SetObjectForceVehiclesToAvoid`
/// - C++ signature: `void SET_OBJECT_FORCE_VEHICLES_TO_AVOID(Entity p0, BOOL p1)`
#[doc(alias = "SET_OBJECT_FORCE_VEHICLES_TO_AVOID")]
#[doc(alias = "SetObjectForceVehiclesToAvoid")]
#[inline]
pub fn set_object_force_vehicles_to_avoid(p0: Entity, p1: bool) {
    invoke(0x309B4C55880CC0D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_OBJECT_GLOW_IN_SAME_TEAM` — Native ID `0x9CD391093154AB0B` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetObjectGlowInSameTeam`
/// - C++ signature: `void SET_OBJECT_GLOW_IN_SAME_TEAM(Entity p0, float p1)`
#[doc(alias = "SET_OBJECT_GLOW_IN_SAME_TEAM")]
#[doc(alias = "SetObjectGlowInSameTeam")]
#[inline]
pub fn set_object_glow_in_same_team(p0: Entity, p1: f32) {
    invoke(0x9CD391093154AB0B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_OBJECT_PHYSICS_PARAMS` — Native ID `0x218206F00920916F` (`corroborated`).
///
/// - FiveM Lua alias: `SetObjectPhysicsParams`
/// - C++ signature: `void SET_OBJECT_PHYSICS_PARAMS(Entity p0, float p1, float p2, Vector3 p3, Vector3 p4, float p5, float p6, float p7)`
#[doc(alias = "SET_OBJECT_PHYSICS_PARAMS")]
#[doc(alias = "SetObjectPhysicsParams")]
#[inline]
pub fn set_object_physics_params(p0: Entity, p1: f32, p2: f32, p3: Vector3, p4: Vector3, p5: f32, p6: f32, p7: f32) {
    invoke(0x218206F00920916F, |args| {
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

/// `OBJECT::SET_OBJECT_SPEED_BOOST_AMOUNT` — Native ID `0x59989637210610E8` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetObjectSpeedBoostAmount`
/// - C++ signature: `void SET_OBJECT_SPEED_BOOST_AMOUNT(Entity p0, BOOL p1)`
#[doc(alias = "SET_OBJECT_SPEED_BOOST_AMOUNT")]
#[doc(alias = "SetObjectSpeedBoostAmount")]
#[inline]
pub fn set_object_speed_boost_amount(p0: Entity, p1: bool) {
    invoke(0x59989637210610E8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_OBJECT_TAKES_DAMAGE_FROM_COLLIDING_WITH_BUILDINGS` — Native ID `0xAAEF5A2D1490E564` (`corroborated`).
///
/// - FiveM Lua alias: `SetObjectTakesDamageFromCollidingWithBuildings`
/// - C++ signature: `void SET_OBJECT_TAKES_DAMAGE_FROM_COLLIDING_WITH_BUILDINGS(Entity p0, BOOL p1)`
#[doc(alias = "SET_OBJECT_TAKES_DAMAGE_FROM_COLLIDING_WITH_BUILDINGS")]
#[doc(alias = "SetObjectTakesDamageFromCollidingWithBuildings")]
#[inline]
pub fn set_object_takes_damage_from_colliding_with_buildings(p0: Entity, p1: bool) {
    invoke(0xAAEF5A2D1490E564, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_OBJECT_TARGETTABLE` — Native ID `0xF0A5027E758C6E96` (`corroborated`).
///
/// - FiveM Lua alias: `SetObjectTargettable`
/// - C++ signature: `void SET_OBJECT_TARGETTABLE(Entity p0, BOOL p1)`
#[doc(alias = "SET_OBJECT_TARGETTABLE")]
#[doc(alias = "SetObjectTargettable")]
#[inline]
pub fn set_object_targettable(p0: Entity, p1: bool) {
    invoke(0xF0A5027E758C6E96, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_OBJECT_TINT_INDEX` — Native ID `0xACDB2FCC68E25FFA` (`corroborated`).
///
/// - FiveM Lua alias: `SetObjectTintIndex`
/// - C++ signature: `void SET_OBJECT_TINT_INDEX(Entity p0, int p1)`
#[doc(alias = "SET_OBJECT_TINT_INDEX")]
#[doc(alias = "SetObjectTintIndex")]
#[inline]
pub fn set_object_tint_index(p0: Entity, p1: i32) {
    invoke(0xACDB2FCC68E25FFA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::SET_PICKUP_NOT_LOOTABLE` — Native ID `0x0DE5F3C56D17809F` (`corroborated`).
///
/// - FiveM Lua alias: `SetPickupNotLootable`
/// - C++ signature: `void SET_PICKUP_NOT_LOOTABLE(Entity p0, BOOL p1)`
#[doc(alias = "SET_PICKUP_NOT_LOOTABLE")]
#[doc(alias = "SetPickupNotLootable")]
#[inline]
pub fn set_pickup_not_lootable(p0: Entity, p1: bool) {
    invoke(0x0DE5F3C56D17809F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::VI_CREATE_OBJECT_ASYNC` — Native ID `0xB5D931480F975EE7` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViCreateObjectAsync`
/// - C++ signature: `Any VI_CREATE_OBJECT_ASYNC(Any p0, Vector3 p1, BOOL p2, BOOL p3, Any p4, BOOL p5, BOOL p6, int p7, Any p8, int p9)`
#[doc(alias = "VI_CREATE_OBJECT_ASYNC")]
#[doc(alias = "ViCreateObjectAsync")]
#[inline]
pub fn vi_create_object_async(p0: Any, p1: Vector3, p2: bool, p3: bool, p4: Any, p5: bool, p6: bool, p7: i32, p8: Any, p9: i32) -> Any {
    invoke(0xB5D931480F975EE7, |args| {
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

/// `OBJECT::_0x022B466821EE9130` — Native ID `0x022B466821EE9130` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x022B466821EE9130`
/// - C++ signature: `void _0x022B466821EE9130(Entity p0, BOOL p1)`
#[doc(alias = "_0x022B466821EE9130")]
#[doc(alias = "N_0x022B466821EE9130")]
#[inline]
pub fn _0x022b466821ee9130(p0: Entity, p1: bool) {
    invoke(0x022B466821EE9130, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x025CAFF2ACF09065` — Native ID `0x025CAFF2ACF09065` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x025CAFF2ACF09065`
/// - C++ signature: `BOOL _0x025CAFF2ACF09065(Entity p0)`
#[doc(alias = "_0x025CAFF2ACF09065")]
#[doc(alias = "N_0x025CAFF2ACF09065")]
#[inline]
pub fn _0x025caff2acf09065(p0: Entity) -> bool {
    invoke(0x025CAFF2ACF09065, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x0BEF5D03B6EBC651` — Native ID `0x0BEF5D03B6EBC651` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0BEF5D03B6EBC651`
/// - C++ signature: `BOOL _0x0BEF5D03B6EBC651(Entity p0)`
#[doc(alias = "_0x0BEF5D03B6EBC651")]
#[doc(alias = "N_0x0BEF5D03B6EBC651")]
#[inline]
pub fn _0x0bef5d03b6ebc651(p0: Entity) -> bool {
    invoke(0x0BEF5D03B6EBC651, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x0C0E746EFC703F7D` — Native ID `0x0C0E746EFC703F7D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0C0E746EFC703F7D`
/// - C++ signature: `Hash _0x0C0E746EFC703F7D(int p0)`
#[doc(alias = "_0x0C0E746EFC703F7D")]
#[doc(alias = "N_0x0C0E746EFC703F7D")]
#[inline]
pub fn _0x0c0e746efc703f7d(p0: i32) -> Hash {
    invoke(0x0C0E746EFC703F7D, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x0FF370C83441E757` — Native ID `0x0FF370C83441E757` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0FF370C83441E757`
/// - C++ signature: `void _0x0FF370C83441E757(Entity p0, BOOL p1)`
#[doc(alias = "_0x0FF370C83441E757")]
#[doc(alias = "N_0x0FF370C83441E757")]
#[inline]
pub fn _0x0ff370c83441e757(p0: Entity, p1: bool) {
    invoke(0x0FF370C83441E757, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x19A0C5033BDC7EBE` — Native ID `0x19A0C5033BDC7EBE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x19A0C5033BDC7EBE`
/// - C++ signature: `int _0x19A0C5033BDC7EBE(Entity p0)`
#[doc(alias = "_0x19A0C5033BDC7EBE")]
#[doc(alias = "N_0x19A0C5033BDC7EBE")]
#[inline]
pub fn _0x19a0c5033bdc7ebe(p0: Entity) -> i32 {
    invoke(0x19A0C5033BDC7EBE, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x1CA2A6463CAA602A` — Native ID `0x1CA2A6463CAA602A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1CA2A6463CAA602A`
/// - C++ signature: `void _0x1CA2A6463CAA602A(Entity p0, BOOL p1)`
#[doc(alias = "_0x1CA2A6463CAA602A")]
#[doc(alias = "N_0x1CA2A6463CAA602A")]
#[inline]
pub fn _0x1ca2a6463caa602a(p0: Entity, p1: bool) {
    invoke(0x1CA2A6463CAA602A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x214E627E7B9B21F8` — Native ID `0x214E627E7B9B21F8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x214E627E7B9B21F8`
/// - C++ signature: `void _0x214E627E7B9B21F8(BOOL p0)`
#[doc(alias = "_0x214E627E7B9B21F8")]
#[doc(alias = "N_0x214E627E7B9B21F8")]
#[inline]
pub fn _0x214e627e7b9b21f8(p0: bool) {
    invoke(0x214E627E7B9B21F8, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x24F3F576C9731D15` — Native ID `0x24F3F576C9731D15` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x24F3F576C9731D15`
/// - C++ signature: `int _0x24F3F576C9731D15(Any p0)`
#[doc(alias = "_0x24F3F576C9731D15")]
#[doc(alias = "N_0x24F3F576C9731D15")]
#[inline]
pub fn _0x24f3f576c9731d15(p0: Any) -> i32 {
    invoke(0x24F3F576C9731D15, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x263424AFBCBFBE12` — Native ID `0x263424AFBCBFBE12` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x263424AFBCBFBE12`
/// - C++ signature: `void _0x263424AFBCBFBE12(Entity p0, BOOL p1)`
#[doc(alias = "_0x263424AFBCBFBE12")]
#[doc(alias = "N_0x263424AFBCBFBE12")]
#[inline]
pub fn _0x263424afbcbfbe12(p0: Entity, p1: bool) {
    invoke(0x263424AFBCBFBE12, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x26EA3D1B72750F90` — Native ID `0x26EA3D1B72750F90` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x26EA3D1B72750F90`
/// - C++ signature: `void _0x26EA3D1B72750F90(Entity p0, Any p1, Any p2, BOOL p3)`
#[doc(alias = "_0x26EA3D1B72750F90")]
#[doc(alias = "N_0x26EA3D1B72750F90")]
#[inline]
pub fn _0x26ea3d1b72750f90(p0: Entity, p1: Any, p2: Any, p3: bool) {
    invoke(0x26EA3D1B72750F90, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `OBJECT::_0x296D6A052E6AD739` — Native ID `0x296D6A052E6AD739` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x296D6A052E6AD739`
/// - C++ signature: `BOOL _0x296D6A052E6AD739(Entity p0)`
#[doc(alias = "_0x296D6A052E6AD739")]
#[doc(alias = "N_0x296D6A052E6AD739")]
#[inline]
pub fn _0x296d6a052e6ad739(p0: Entity) -> bool {
    invoke(0x296D6A052E6AD739, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x2B4E089BA69A7F64` — Native ID `0x2B4E089BA69A7F64` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2B4E089BA69A7F64`
/// - C++ signature: `void _0x2B4E089BA69A7F64(Entity p0, BOOL p1)`
#[doc(alias = "_0x2B4E089BA69A7F64")]
#[doc(alias = "N_0x2B4E089BA69A7F64")]
#[inline]
pub fn _0x2b4e089ba69a7f64(p0: Entity, p1: bool) {
    invoke(0x2B4E089BA69A7F64, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x2C0B666F97C78603` — Native ID `0x2C0B666F97C78603` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2C0B666F97C78603`
/// - C++ signature: `void _0x2C0B666F97C78603(Hash p0)`
#[doc(alias = "_0x2C0B666F97C78603")]
#[doc(alias = "N_0x2C0B666F97C78603")]
#[inline]
pub fn _0x2c0b666f97c78603(p0: Hash) {
    invoke(0x2C0B666F97C78603, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x2C5AF4C43264E58B` — Native ID `0x2C5AF4C43264E58B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2C5AF4C43264E58B`
/// - C++ signature: `void _0x2C5AF4C43264E58B(Entity p0, BOOL p1)`
#[doc(alias = "_0x2C5AF4C43264E58B")]
#[doc(alias = "N_0x2C5AF4C43264E58B")]
#[inline]
pub fn _0x2c5af4c43264e58b(p0: Entity, p1: bool) {
    invoke(0x2C5AF4C43264E58B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x30B517F0D9A361B2` — Native ID `0x30B517F0D9A361B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x30B517F0D9A361B2`
/// - C++ signature: `BOOL _0x30B517F0D9A361B2(Entity p0, BOOL p1)`
#[doc(alias = "_0x30B517F0D9A361B2")]
#[doc(alias = "N_0x30B517F0D9A361B2")]
#[inline]
pub fn _0x30b517f0d9a361b2(p0: Entity, p1: bool) -> bool {
    invoke(0x30B517F0D9A361B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x37FAB8C8CE7F39E4` — Native ID `0x37FAB8C8CE7F39E4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x37FAB8C8CE7F39E4`
/// - C++ signature: `void _0x37FAB8C8CE7F39E4(Entity p0)`
#[doc(alias = "_0x37FAB8C8CE7F39E4")]
#[doc(alias = "N_0x37FAB8C8CE7F39E4")]
#[inline]
pub fn _0x37fab8c8ce7f39e4(p0: Entity) {
    invoke(0x37FAB8C8CE7F39E4, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x3A5FF20611E0852E` — Native ID `0x3A5FF20611E0852E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3A5FF20611E0852E`
/// - C++ signature: `void _0x3A5FF20611E0852E(Entity p0, int p1)`
#[doc(alias = "_0x3A5FF20611E0852E")]
#[doc(alias = "N_0x3A5FF20611E0852E")]
#[inline]
pub fn _0x3a5ff20611e0852e(p0: Entity, p1: i32) {
    invoke(0x3A5FF20611E0852E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x3A790A69AA5B1055` — Native ID `0x3A790A69AA5B1055` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3A790A69AA5B1055`
/// - C++ signature: `void _0x3A790A69AA5B1055(Hash p0, Any p1)`
#[doc(alias = "_0x3A790A69AA5B1055")]
#[doc(alias = "N_0x3A790A69AA5B1055")]
#[inline]
pub fn _0x3a790a69aa5b1055(p0: Hash, p1: Any) {
    invoke(0x3A790A69AA5B1055, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x3C83482294263CEA` — Native ID `0x3C83482294263CEA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3C83482294263CEA`
/// - C++ signature: `void _0x3C83482294263CEA(Entity p0, int p1)`
#[doc(alias = "_0x3C83482294263CEA")]
#[doc(alias = "N_0x3C83482294263CEA")]
#[inline]
pub fn _0x3c83482294263cea(p0: Entity, p1: i32) {
    invoke(0x3C83482294263CEA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x424FA48F4E6D5D82` — Native ID `0x424FA48F4E6D5D82` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x424FA48F4E6D5D82`
/// - C++ signature: `void _0x424FA48F4E6D5D82(Hash p0, Entity p1, Any p2)`
#[doc(alias = "_0x424FA48F4E6D5D82")]
#[doc(alias = "N_0x424FA48F4E6D5D82")]
#[inline]
pub fn _0x424fa48f4e6d5d82(p0: Hash, p1: Entity, p2: Any) {
    invoke(0x424FA48F4E6D5D82, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::_0x47A38E27535068A9` — Native ID `0x47A38E27535068A9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x47A38E27535068A9`
/// - C++ signature: `BOOL _0x47A38E27535068A9(Entity p0)`
#[doc(alias = "_0x47A38E27535068A9")]
#[doc(alias = "N_0x47A38E27535068A9")]
#[inline]
pub fn _0x47a38e27535068a9(p0: Entity) -> bool {
    invoke(0x47A38E27535068A9, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x48F4E68CB83A49BF` — Native ID `0x48F4E68CB83A49BF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48F4E68CB83A49BF`
/// - C++ signature: `void _0x48F4E68CB83A49BF(Entity p0, BOOL p1, int p2)`
#[doc(alias = "_0x48F4E68CB83A49BF")]
#[doc(alias = "N_0x48F4E68CB83A49BF")]
#[inline]
pub fn _0x48f4e68cb83a49bf(p0: Entity, p1: bool, p2: i32) {
    invoke(0x48F4E68CB83A49BF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::_0x5A8349804CB73DEB` — Native ID `0x5A8349804CB73DEB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5A8349804CB73DEB`
/// - C++ signature: `BOOL _0x5A8349804CB73DEB(int p0, int p1, Any p2, BOOL p3)`
#[doc(alias = "_0x5A8349804CB73DEB")]
#[doc(alias = "N_0x5A8349804CB73DEB")]
#[inline]
pub fn _0x5a8349804cb73deb(p0: i32, p1: i32, p2: Any, p3: bool) -> bool {
    invoke(0x5A8349804CB73DEB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `OBJECT::_0x5E4DAB1B523144E7` — Native ID `0x5E4DAB1B523144E7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5E4DAB1B523144E7`
/// - C++ signature: `void _0x5E4DAB1B523144E7(Entity p0, float p1)`
#[doc(alias = "_0x5E4DAB1B523144E7")]
#[doc(alias = "N_0x5E4DAB1B523144E7")]
#[inline]
pub fn _0x5e4dab1b523144e7(p0: Entity, p1: f32) {
    invoke(0x5E4DAB1B523144E7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x62A9BE8131B3751D` — Native ID `0x62A9BE8131B3751D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x62A9BE8131B3751D`
/// - C++ signature: `BOOL _0x62A9BE8131B3751D()`
#[doc(alias = "_0x62A9BE8131B3751D")]
#[doc(alias = "N_0x62A9BE8131B3751D")]
#[inline]
pub fn _0x62a9be8131b3751d() -> bool {
    invoke(0x62A9BE8131B3751D, |_| {})
}

/// `OBJECT::_0x63F2CFDEDA1DC8D3` — Native ID `0x63F2CFDEDA1DC8D3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x63F2CFDEDA1DC8D3`
/// - C++ signature: `void _0x63F2CFDEDA1DC8D3(Entity p0)`
#[doc(alias = "_0x63F2CFDEDA1DC8D3")]
#[doc(alias = "N_0x63F2CFDEDA1DC8D3")]
#[inline]
pub fn _0x63f2cfdeda1dc8d3(p0: Entity) {
    invoke(0x63F2CFDEDA1DC8D3, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x6AA98A5ECE88B9C7` — Native ID `0x6AA98A5ECE88B9C7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6AA98A5ECE88B9C7`
/// - C++ signature: `BOOL _0x6AA98A5ECE88B9C7()`
#[doc(alias = "_0x6AA98A5ECE88B9C7")]
#[doc(alias = "N_0x6AA98A5ECE88B9C7")]
#[inline]
pub fn _0x6aa98a5ece88b9c7() -> bool {
    invoke(0x6AA98A5ECE88B9C7, |_| {})
}

/// `OBJECT::_0x6CAF7C79B4758F44` — Native ID `0x6CAF7C79B4758F44` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6CAF7C79B4758F44`
/// - C++ signature: `void _0x6CAF7C79B4758F44(Entity p0, BOOL p1)`
#[doc(alias = "_0x6CAF7C79B4758F44")]
#[doc(alias = "N_0x6CAF7C79B4758F44")]
#[inline]
pub fn _0x6caf7c79b4758f44(p0: Entity, p1: bool) {
    invoke(0x6CAF7C79B4758F44, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x6EDBDCC629CCFFFE` — Native ID `0x6EDBDCC629CCFFFE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6EDBDCC629CCFFFE`
/// - C++ signature: `Hash _0x6EDBDCC629CCFFFE(int p0)`
#[doc(alias = "_0x6EDBDCC629CCFFFE")]
#[doc(alias = "N_0x6EDBDCC629CCFFFE")]
#[inline]
pub fn _0x6edbdcc629ccfffe(p0: i32) -> Hash {
    invoke(0x6EDBDCC629CCFFFE, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x72B6A7519D066200` — Native ID `0x72B6A7519D066200` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x72B6A7519D066200`
/// - C++ signature: `void _0x72B6A7519D066200(Entity p0, BOOL p1)`
#[doc(alias = "_0x72B6A7519D066200")]
#[doc(alias = "N_0x72B6A7519D066200")]
#[inline]
pub fn _0x72b6a7519d066200(p0: Entity, p1: bool) {
    invoke(0x72B6A7519D066200, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x73F81ED2B2C0D074` — Native ID `0x73F81ED2B2C0D074` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x73F81ED2B2C0D074`
/// - C++ signature: `BOOL _0x73F81ED2B2C0D074(Entity p0)`
#[doc(alias = "_0x73F81ED2B2C0D074")]
#[doc(alias = "N_0x73F81ED2B2C0D074")]
#[inline]
pub fn _0x73f81ed2b2c0d074(p0: Entity) -> bool {
    invoke(0x73F81ED2B2C0D074, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x76F4E17736ADDD93` — Native ID `0x76F4E17736ADDD93` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x76F4E17736ADDD93`
/// - C++ signature: `void _0x76F4E17736ADDD93(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "_0x76F4E17736ADDD93")]
#[doc(alias = "N_0x76F4E17736ADDD93")]
#[inline]
pub fn _0x76f4e17736addd93(p0: Entity, p1: i32, p2: i32, p3: i32) {
    invoke(0x76F4E17736ADDD93, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `OBJECT::_0x78CF3C612952D30F` — Native ID `0x78CF3C612952D30F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x78CF3C612952D30F`
/// - C++ signature: `void _0x78CF3C612952D30F(Entity p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x78CF3C612952D30F")]
#[doc(alias = "N_0x78CF3C612952D30F")]
#[inline]
pub fn _0x78cf3c612952d30f(p0: Entity, p1: bool, p2: bool, p3: bool) {
    invoke(0x78CF3C612952D30F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `OBJECT::_0x7ACB8F8EAA69A1D7` — Native ID `0x7ACB8F8EAA69A1D7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7ACB8F8EAA69A1D7`
/// - C++ signature: `void _0x7ACB8F8EAA69A1D7()`
#[doc(alias = "_0x7ACB8F8EAA69A1D7")]
#[doc(alias = "N_0x7ACB8F8EAA69A1D7")]
#[inline]
pub fn _0x7acb8f8eaa69a1d7() {
    invoke(0x7ACB8F8EAA69A1D7, |_| {})
}

/// `OBJECT::_0x82ED7FBC8826B3C3` — Native ID `0x82ED7FBC8826B3C3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x82ED7FBC8826B3C3`
/// - C++ signature: `int _0x82ED7FBC8826B3C3(Entity p0)`
#[doc(alias = "_0x82ED7FBC8826B3C3")]
#[doc(alias = "N_0x82ED7FBC8826B3C3")]
#[inline]
pub fn _0x82ed7fbc8826b3c3(p0: Entity) -> i32 {
    invoke(0x82ED7FBC8826B3C3, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x86136ED3E98E15B0` — Native ID `0x86136ED3E98E15B0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x86136ED3E98E15B0`
/// - C++ signature: `void _0x86136ED3E98E15B0(Entity p0, BOOL p1)`
#[doc(alias = "_0x86136ED3E98E15B0")]
#[doc(alias = "N_0x86136ED3E98E15B0")]
#[inline]
pub fn _0x86136ed3e98e15b0(p0: Entity, p1: bool) {
    invoke(0x86136ED3E98E15B0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x8E1A2837A38068D9` — Native ID `0x8E1A2837A38068D9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8E1A2837A38068D9`
/// - C++ signature: `BOOL _0x8E1A2837A38068D9(int p0, int p1)`
#[doc(alias = "_0x8E1A2837A38068D9")]
#[doc(alias = "N_0x8E1A2837A38068D9")]
#[inline]
pub fn _0x8e1a2837a38068d9(p0: i32, p1: i32) -> bool {
    invoke(0x8E1A2837A38068D9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x90BBF18029130F9D` — Native ID `0x90BBF18029130F9D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x90BBF18029130F9D`
/// - C++ signature: `void _0x90BBF18029130F9D(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x90BBF18029130F9D")]
#[doc(alias = "N_0x90BBF18029130F9D")]
#[inline]
pub fn _0x90bbf18029130f9d(p0: Entity, p1: bool, p2: bool) {
    invoke(0x90BBF18029130F9D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::_0x942DD628601D9452` — Native ID `0x942DD628601D9452` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x942DD628601D9452`
/// - C++ signature: `void _0x942DD628601D9452()`
#[doc(alias = "_0x942DD628601D9452")]
#[doc(alias = "N_0x942DD628601D9452")]
#[inline]
pub fn _0x942dd628601d9452() {
    invoke(0x942DD628601D9452, |_| {})
}

/// `OBJECT::_0x94DEE5E8B9DAF941` — Native ID `0x94DEE5E8B9DAF941` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x94DEE5E8B9DAF941`
/// - C++ signature: `int _0x94DEE5E8B9DAF941(Entity p0)`
#[doc(alias = "_0x94DEE5E8B9DAF941")]
#[doc(alias = "N_0x94DEE5E8B9DAF941")]
#[inline]
pub fn _0x94dee5e8b9daf941(p0: Entity) -> i32 {
    invoke(0x94DEE5E8B9DAF941, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x95B2FC8B4221753B` — Native ID `0x95B2FC8B4221753B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x95B2FC8B4221753B`
/// - C++ signature: `void _0x95B2FC8B4221753B(Entity p0, int p1)`
#[doc(alias = "_0x95B2FC8B4221753B")]
#[doc(alias = "N_0x95B2FC8B4221753B")]
#[inline]
pub fn _0x95b2fc8b4221753b(p0: Entity, p1: i32) {
    invoke(0x95B2FC8B4221753B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x95D8CC32BFAFCE0B` — Native ID `0x95D8CC32BFAFCE0B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x95D8CC32BFAFCE0B`
/// - C++ signature: `void _0x95D8CC32BFAFCE0B(Entity p0, int p1, int p2, float p3)`
#[doc(alias = "_0x95D8CC32BFAFCE0B")]
#[doc(alias = "N_0x95D8CC32BFAFCE0B")]
#[inline]
pub fn _0x95d8cc32bfafce0b(p0: Entity, p1: i32, p2: i32, p3: f32) {
    invoke(0x95D8CC32BFAFCE0B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `OBJECT::_0x99AA091336E23A77` — Native ID `0x99AA091336E23A77` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x99AA091336E23A77`
/// - C++ signature: `BOOL _0x99AA091336E23A77(Entity p0)`
#[doc(alias = "_0x99AA091336E23A77")]
#[doc(alias = "N_0x99AA091336E23A77")]
#[inline]
pub fn _0x99aa091336e23a77(p0: Entity) -> bool {
    invoke(0x99AA091336E23A77, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0x9EA506425251CEF5` — Native ID `0x9EA506425251CEF5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9EA506425251CEF5`
/// - C++ signature: `void _0x9EA506425251CEF5(Entity p0, BOOL p1)`
#[doc(alias = "_0x9EA506425251CEF5")]
#[doc(alias = "N_0x9EA506425251CEF5")]
#[inline]
pub fn _0x9ea506425251cef5(p0: Entity, p1: bool) {
    invoke(0x9EA506425251CEF5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0x9F27FDEB59666A81` — Native ID `0x9F27FDEB59666A81` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9F27FDEB59666A81`
/// - C++ signature: `BOOL _0x9F27FDEB59666A81(int p0)`
#[doc(alias = "_0x9F27FDEB59666A81")]
#[doc(alias = "N_0x9F27FDEB59666A81")]
#[inline]
pub fn _0x9f27fdeb59666a81(p0: i32) -> bool {
    invoke(0x9F27FDEB59666A81, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0xA1ECCE88F4CC110F` — Native ID `0xA1ECCE88F4CC110F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA1ECCE88F4CC110F`
/// - C++ signature: `BOOL _0xA1ECCE88F4CC110F(Entity p0)`
#[doc(alias = "_0xA1ECCE88F4CC110F")]
#[doc(alias = "N_0xA1ECCE88F4CC110F")]
#[inline]
pub fn _0xa1ecce88f4cc110f(p0: Entity) -> bool {
    invoke(0xA1ECCE88F4CC110F, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0xA22ED4904073E43C` — Native ID `0xA22ED4904073E43C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA22ED4904073E43C`
/// - C++ signature: `void _0xA22ED4904073E43C(Hash p0, BOOL p1)`
#[doc(alias = "_0xA22ED4904073E43C")]
#[doc(alias = "N_0xA22ED4904073E43C")]
#[inline]
pub fn _0xa22ed4904073e43c(p0: Hash, p1: bool) {
    invoke(0xA22ED4904073E43C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0xADD7D9C0205EDC80` — Native ID `0xADD7D9C0205EDC80` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xADD7D9C0205EDC80`
/// - C++ signature: `void _0xADD7D9C0205EDC80(Entity p0, Entity p1)`
#[doc(alias = "_0xADD7D9C0205EDC80")]
#[doc(alias = "N_0xADD7D9C0205EDC80")]
#[inline]
pub fn _0xadd7d9c0205edc80(p0: Entity, p1: Entity) {
    invoke(0xADD7D9C0205EDC80, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0xC3144654613674A9` — Native ID `0xC3144654613674A9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC3144654613674A9`
/// - C++ signature: `void _0xC3144654613674A9(BOOL p0)`
#[doc(alias = "_0xC3144654613674A9")]
#[doc(alias = "N_0xC3144654613674A9")]
#[inline]
pub fn _0xc3144654613674a9(p0: bool) {
    invoke(0xC3144654613674A9, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0xC324BB1B5ACEEFBB` — Native ID `0xC324BB1B5ACEEFBB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC324BB1B5ACEEFBB`
/// - C++ signature: `void _0xC324BB1B5ACEEFBB(int p0, int p1, Any p2)`
#[doc(alias = "_0xC324BB1B5ACEEFBB")]
#[doc(alias = "N_0xC324BB1B5ACEEFBB")]
#[inline]
pub fn _0xc324bb1b5aceefbb(p0: i32, p1: i32, p2: Any) {
    invoke(0xC324BB1B5ACEEFBB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::_0xCC3E4B57B7CE42AB` — Native ID `0xCC3E4B57B7CE42AB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCC3E4B57B7CE42AB`
/// - C++ signature: `void _0xCC3E4B57B7CE42AB(Entity p0, float p1)`
#[doc(alias = "_0xCC3E4B57B7CE42AB")]
#[doc(alias = "N_0xCC3E4B57B7CE42AB")]
#[inline]
pub fn _0xcc3e4b57b7ce42ab(p0: Entity, p1: f32) {
    invoke(0xCC3E4B57B7CE42AB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0xD6344483D0CD661B` — Native ID `0xD6344483D0CD661B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD6344483D0CD661B`
/// - C++ signature: `BOOL _0xD6344483D0CD661B(Entity p0, float p1, float p2, BOOL p3)`
#[doc(alias = "_0xD6344483D0CD661B")]
#[doc(alias = "N_0xD6344483D0CD661B")]
#[inline]
pub fn _0xd6344483d0cd661b(p0: Entity, p1: f32, p2: f32, p3: bool) -> bool {
    invoke(0xD6344483D0CD661B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `OBJECT::_0xE2EB7E2EB1B8BA6C` — Native ID `0xE2EB7E2EB1B8BA6C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE2EB7E2EB1B8BA6C`
/// - C++ signature: `BOOL _0xE2EB7E2EB1B8BA6C(Entity p0)`
#[doc(alias = "_0xE2EB7E2EB1B8BA6C")]
#[doc(alias = "N_0xE2EB7E2EB1B8BA6C")]
#[inline]
pub fn _0xe2eb7e2eb1b8ba6c(p0: Entity) -> bool {
    invoke(0xE2EB7E2EB1B8BA6C, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0xED5232186B69FB6C` — Native ID `0xED5232186B69FB6C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xED5232186B69FB6C`
/// - C++ signature: `int _0xED5232186B69FB6C(Entity p0)`
#[doc(alias = "_0xED5232186B69FB6C")]
#[doc(alias = "N_0xED5232186B69FB6C")]
#[inline]
pub fn _0xed5232186b69fb6c(p0: Entity) -> i32 {
    invoke(0xED5232186B69FB6C, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0xF136C94E1547734E` — Native ID `0xF136C94E1547734E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF136C94E1547734E`
/// - C++ signature: `Hash _0xF136C94E1547734E(int p0)`
#[doc(alias = "_0xF136C94E1547734E")]
#[doc(alias = "N_0xF136C94E1547734E")]
#[inline]
pub fn _0xf136c94e1547734e(p0: i32) -> Hash {
    invoke(0xF136C94E1547734E, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0xF96D5A8E41EFEA9D` — Native ID `0xF96D5A8E41EFEA9D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF96D5A8E41EFEA9D`
/// - C++ signature: `void _0xF96D5A8E41EFEA9D(Entity p0, int p1, int p2, BOOL p3)`
#[doc(alias = "_0xF96D5A8E41EFEA9D")]
#[doc(alias = "N_0xF96D5A8E41EFEA9D")]
#[inline]
pub fn _0xf96d5a8e41efea9d(p0: Entity, p1: i32, p2: i32, p3: bool) {
    invoke(0xF96D5A8E41EFEA9D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `OBJECT::_0xFB2F78A04FC0C8EE` — Native ID `0xFB2F78A04FC0C8EE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFB2F78A04FC0C8EE`
/// - C++ signature: `void _0xFB2F78A04FC0C8EE(Entity p0, int p1)`
#[doc(alias = "_0xFB2F78A04FC0C8EE")]
#[doc(alias = "N_0xFB2F78A04FC0C8EE")]
#[inline]
pub fn _0xfb2f78a04fc0c8ee(p0: Entity, p1: i32) {
    invoke(0xFB2F78A04FC0C8EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_0xFC9F28BE7220A67E` — Native ID `0xFC9F28BE7220A67E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFC9F28BE7220A67E`
/// - C++ signature: `BOOL _0xFC9F28BE7220A67E(Entity p0)`
#[doc(alias = "_0xFC9F28BE7220A67E")]
#[doc(alias = "N_0xFC9F28BE7220A67E")]
#[inline]
pub fn _0xfc9f28be7220a67e(p0: Entity) -> bool {
    invoke(0xFC9F28BE7220A67E, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_0xFD99EB6F2171EFEA` — Native ID `0xFD99EB6F2171EFEA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFD99EB6F2171EFEA`
/// - C++ signature: `Vector3 _0xFD99EB6F2171EFEA(Vector3 p0, Vector3 p1, Vector3 p2)`
#[doc(alias = "_0xFD99EB6F2171EFEA")]
#[doc(alias = "N_0xFD99EB6F2171EFEA")]
#[inline]
pub fn _0xfd99eb6f2171efea(p0: Vector3, p1: Vector3, p2: Vector3) -> Vector3 {
    invoke(0xFD99EB6F2171EFEA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::_DAMAGE_OBJECT_FRAGMENT_BY_INDEX` — Native ID `0x406466F555530CC3` (`guide`).
///
/// - FiveM Lua alias: `_DamageObjectFragmentByIndex`
/// - C++ signature: `void _DAMAGE_OBJECT_FRAGMENT_BY_INDEX(Entity p0, int p1)`
#[doc(alias = "_DAMAGE_OBJECT_FRAGMENT_BY_INDEX")]
#[doc(alias = "_DamageObjectFragmentByIndex")]
#[inline]
pub fn _damage_object_fragment_by_index(p0: Entity, p1: i32) {
    invoke(0x406466F555530CC3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_DOOR_SYSTEM_CHECK_ACTION_FLAG` — Native ID `0x4F3FC8D791D557F4` (`guide`).
///
/// - FiveM Lua alias: `_DoorSystemCheckActionFlag`
/// - C++ signature: `BOOL _DOOR_SYSTEM_CHECK_ACTION_FLAG(Hash p0, int p1)`
#[doc(alias = "_DOOR_SYSTEM_CHECK_ACTION_FLAG")]
#[doc(alias = "_DoorSystemCheckActionFlag")]
#[inline]
pub fn _door_system_check_action_flag(p0: Hash, p1: i32) -> bool {
    invoke(0x4F3FC8D791D557F4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_DOOR_SYSTEM_CLEAR_FORCED_OPEN_PLAYER` — Native ID `0x14F139BAADCF40CB` (`guide`).
///
/// - FiveM Lua alias: `_DoorSystemClearForcedOpenPlayer`
/// - C++ signature: `void _DOOR_SYSTEM_CLEAR_FORCED_OPEN_PLAYER(Any p0)`
#[doc(alias = "_DOOR_SYSTEM_CLEAR_FORCED_OPEN_PLAYER")]
#[doc(alias = "_DoorSystemClearForcedOpenPlayer")]
#[inline]
pub fn _door_system_clear_forced_open_player(p0: Any) {
    invoke(0x14F139BAADCF40CB, |args| {
        push_arg(args, &p0);
    })
}

/// `OBJECT::_SET_OBJECT_BREAK_SCALE` — Native ID `0xE809A77600466002` (`guide`).
///
/// - FiveM Lua alias: `_SetObjectBreakScale`
/// - C++ signature: `void _SET_OBJECT_BREAK_SCALE(Entity p0, float p1)`
#[doc(alias = "_SET_OBJECT_BREAK_SCALE")]
#[doc(alias = "_SetObjectBreakScale")]
#[inline]
pub fn _set_object_break_scale(p0: Entity, p1: f32) {
    invoke(0xE809A77600466002, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_SET_OBJECT_BURN_LEVEL` — Native ID `0x2324453AD86839CC` (`guide`).
///
/// - FiveM Lua alias: `_SetObjectBurnLevel`
/// - C++ signature: `void _SET_OBJECT_BURN_LEVEL(Entity p0, float p1, BOOL p2)`
#[doc(alias = "_SET_OBJECT_BURN_LEVEL")]
#[doc(alias = "_SetObjectBurnLevel")]
#[inline]
pub fn _set_object_burn_level(p0: Entity, p1: f32, p2: bool) {
    invoke(0x2324453AD86839CC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `OBJECT::_SET_OBJECT_INTERACTION_PRESET` — Native ID `0x010C80883550D433` (`guide`).
///
/// - FiveM Lua alias: `_SetObjectInteractionPreset`
/// - C++ signature: `void _SET_OBJECT_INTERACTION_PRESET(Entity p0, int p1)`
#[doc(alias = "_SET_OBJECT_INTERACTION_PRESET")]
#[doc(alias = "_SetObjectInteractionPreset")]
#[inline]
pub fn _set_object_interaction_preset(p0: Entity, p1: i32) {
    invoke(0x010C80883550D433, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_SET_OBJECT_KICKABLE` — Native ID `0x2B67D96048FE825B` (`guide`).
///
/// - FiveM Lua alias: `_SetObjectKickable`
/// - C++ signature: `void _SET_OBJECT_KICKABLE(Entity p0, BOOL p1)`
#[doc(alias = "_SET_OBJECT_KICKABLE")]
#[doc(alias = "_SetObjectKickable")]
#[inline]
pub fn _set_object_kickable(p0: Entity, p1: bool) {
    invoke(0x2B67D96048FE825B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `OBJECT::_SET_OBJECT_TARGETTABLE_FOCUS` — Native ID `0xB8E55F715DD8ED17` (`guide`).
///
/// - FiveM Lua alias: `_SetObjectTargettableFocus`
/// - C++ signature: `void _SET_OBJECT_TARGETTABLE_FOCUS(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_SET_OBJECT_TARGETTABLE_FOCUS")]
#[doc(alias = "_SetObjectTargettableFocus")]
#[inline]
pub fn _set_object_targettable_focus(p0: Entity, p1: bool, p2: bool) {
    invoke(0xB8E55F715DD8ED17, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
