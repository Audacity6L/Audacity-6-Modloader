//! GTA VI `VEHICLE` native functions (444 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `VEHICLE::ARE_ANY_VEHICLE_SEATS_FREE` — Native ID `0xA5E49BD65F5BDBAF` (`corroborated`).
///
/// - FiveM Lua alias: `AreAnyVehicleSeatsFree`
/// - C++ signature: `BOOL ARE_ANY_VEHICLE_SEATS_FREE(Entity p0, BOOL p1)`
#[doc(alias = "ARE_ANY_VEHICLE_SEATS_FREE")]
#[doc(alias = "AreAnyVehicleSeatsFree")]
#[inline]
pub fn are_any_vehicle_seats_free(p0: Entity, p1: bool) -> bool {
    invoke(0xA5E49BD65F5BDBAF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::ARE_PLANE_CONTROL_PANELS_INTACT` — Native ID `0x5D6E3ED8190FB1A0` (`inferred-medium`).
///
/// - FiveM Lua alias: `ArePlaneControlPanelsIntact`
/// - C++ signature: `BOOL ARE_PLANE_CONTROL_PANELS_INTACT(Entity p0, BOOL p1)`
#[doc(alias = "ARE_PLANE_CONTROL_PANELS_INTACT")]
#[doc(alias = "ArePlaneControlPanelsIntact")]
#[inline]
pub fn are_plane_control_panels_intact(p0: Entity, p1: bool) -> bool {
    invoke(0x5D6E3ED8190FB1A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::ARE_WINGS_OF_PLANE_INTACT` — Native ID `0x4563A26F481C4259` (`inferred-medium`).
///
/// - FiveM Lua alias: `AreWingsOfPlaneIntact`
/// - C++ signature: `BOOL ARE_WINGS_OF_PLANE_INTACT(Entity p0)`
#[doc(alias = "ARE_WINGS_OF_PLANE_INTACT")]
#[doc(alias = "AreWingsOfPlaneIntact")]
#[inline]
pub fn are_wings_of_plane_intact(p0: Entity) -> bool {
    invoke(0x4563A26F481C4259, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::ATTACH_CONTAINER_TO_HANDLER_FRAME_WHEN_LINED_UP` — Native ID `0x3834F382E4AF4596` (`inferred-high`).
///
/// - FiveM Lua alias: `AttachContainerToHandlerFrameWhenLinedUp`
/// - C++ signature: `void ATTACH_CONTAINER_TO_HANDLER_FRAME_WHEN_LINED_UP(Entity p0, Entity p1)`
#[doc(alias = "ATTACH_CONTAINER_TO_HANDLER_FRAME_WHEN_LINED_UP")]
#[doc(alias = "AttachContainerToHandlerFrameWhenLinedUp")]
#[inline]
pub fn attach_container_to_handler_frame_when_lined_up(p0: Entity, p1: Entity) {
    invoke(0x3834F382E4AF4596, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::ATTACH_VEHICLE_TO_TRAILER` — Native ID `0x7423906E9A963923` (`inferred-high`).
///
/// - FiveM Lua alias: `AttachVehicleToTrailer`
/// - C++ signature: `void ATTACH_VEHICLE_TO_TRAILER(Entity p0, Entity p1, float p2)`
#[doc(alias = "ATTACH_VEHICLE_TO_TRAILER")]
#[doc(alias = "AttachVehicleToTrailer")]
#[inline]
pub fn attach_vehicle_to_trailer(p0: Entity, p1: Entity, p2: f32) {
    invoke(0x7423906E9A963923, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::BRING_VEHICLE_TO_HALT` — Native ID `0x61CD95DFD9F4170F` (`corroborated`).
///
/// - FiveM Lua alias: `BringVehicleToHalt`
/// - C++ signature: `void BRING_VEHICLE_TO_HALT(Entity p0, float p1, int p2, BOOL p3, BOOL p4)`
#[doc(alias = "BRING_VEHICLE_TO_HALT")]
#[doc(alias = "BringVehicleToHalt")]
#[inline]
pub fn bring_vehicle_to_halt(p0: Entity, p1: f32, p2: i32, p3: bool, p4: bool) {
    invoke(0x61CD95DFD9F4170F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::DELETE_ALL_TRAINS` — Native ID `0x7A0E80085CEDF5EC` (`corroborated`).
///
/// - FiveM Lua alias: `DeleteAllTrains`
/// - C++ signature: `void DELETE_ALL_TRAINS()`
#[doc(alias = "DELETE_ALL_TRAINS")]
#[doc(alias = "DeleteAllTrains")]
#[inline]
pub fn delete_all_trains() {
    invoke(0x7A0E80085CEDF5EC, |_| {})
}

/// `VEHICLE::DELETE_MISSION_TRAIN` — Native ID `0xF8174A8FF2C9CF04` (`corroborated`).
///
/// - FiveM Lua alias: `DeleteMissionTrain`
/// - C++ signature: `void DELETE_MISSION_TRAIN(Any p0)`
#[doc(alias = "DELETE_MISSION_TRAIN")]
#[doc(alias = "DeleteMissionTrain")]
#[inline]
pub fn delete_mission_train(p0: Any) {
    invoke(0xF8174A8FF2C9CF04, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::DELETE_VEHICLE` — Native ID `0x73B58F071DF56F62` (`corroborated`).
///
/// - FiveM Lua alias: `DeleteVehicle`
/// - C++ signature: `void DELETE_VEHICLE(Any p0)`
#[doc(alias = "DELETE_VEHICLE")]
#[doc(alias = "DeleteVehicle")]
#[inline]
pub fn delete_vehicle(p0: Any) {
    invoke(0x73B58F071DF56F62, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::EXPLODE_VEHICLE` — Native ID `0x13A896288A231261` (`corroborated`).
///
/// - FiveM Lua alias: `ExplodeVehicle`
/// - C++ signature: `void EXPLODE_VEHICLE(Entity p0, BOOL p1, BOOL p2, Entity p3)`
#[doc(alias = "EXPLODE_VEHICLE")]
#[doc(alias = "ExplodeVehicle")]
#[inline]
pub fn explode_vehicle(p0: Entity, p1: bool, p2: bool, p3: Entity) {
    invoke(0x13A896288A231261, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::GET_CLOSEST_VEHICLE` — Native ID `0xC9BAE7E4AD0BA2FC` (`corroborated`).
///
/// - FiveM Lua alias: `GetClosestVehicle`
/// - C++ signature: `Entity GET_CLOSEST_VEHICLE(Vector3 p0, float p1, Hash p2, int p3)`
#[doc(alias = "GET_CLOSEST_VEHICLE")]
#[doc(alias = "GetClosestVehicle")]
#[inline]
pub fn get_closest_vehicle(p0: Vector3, p1: f32, p2: Hash, p3: i32) -> Entity {
    invoke(0xC9BAE7E4AD0BA2FC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::GET_DRIVER_OF_VEHICLE` — Native ID `0x9C8175D8D69C4A3E` (`corroborated`).
///
/// - FiveM Lua alias: `GetDriverOfVehicle`
/// - C++ signature: `Entity GET_DRIVER_OF_VEHICLE(Entity p0)`
#[doc(alias = "GET_DRIVER_OF_VEHICLE")]
#[doc(alias = "GetDriverOfVehicle")]
#[inline]
pub fn get_driver_of_vehicle(p0: Entity) -> Entity {
    invoke(0x9C8175D8D69C4A3E, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_ENTITY_ATTACHED_TO_CARGOBOB` — Native ID `0x6F01E9E1DD20E629` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetEntityAttachedToCargobob`
/// - C++ signature: `Entity GET_ENTITY_ATTACHED_TO_CARGOBOB(Entity p0)`
#[doc(alias = "GET_ENTITY_ATTACHED_TO_CARGOBOB")]
#[doc(alias = "GetEntityAttachedToCargobob")]
#[inline]
pub fn get_entity_attached_to_cargobob(p0: Entity) -> Entity {
    invoke(0x6F01E9E1DD20E629, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_ENTITY_ATTACHED_TO_TOW_TRUCK` — Native ID `0xC0A55E5736330E13` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetEntityAttachedToTowTruck`
/// - C++ signature: `Entity GET_ENTITY_ATTACHED_TO_TOW_TRUCK(Entity p0)`
#[doc(alias = "GET_ENTITY_ATTACHED_TO_TOW_TRUCK")]
#[doc(alias = "GetEntityAttachedToTowTruck")]
#[inline]
pub fn get_entity_attached_to_tow_truck(p0: Entity) -> Entity {
    invoke(0xC0A55E5736330E13, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_LANDING_GEAR_STATE` — Native ID `0xE0A329F24C24000F` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetLandingGearState`
/// - C++ signature: `int GET_LANDING_GEAR_STATE(Entity p0)`
#[doc(alias = "GET_LANDING_GEAR_STATE")]
#[doc(alias = "GetLandingGearState")]
#[inline]
pub fn get_landing_gear_state(p0: Entity) -> i32 {
    invoke(0xE0A329F24C24000F, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_LAST_PED_IN_VEHICLE_SEAT` — Native ID `0x011502588BA7C4E6` (`corroborated`).
///
/// - FiveM Lua alias: `GetLastPedInVehicleSeat`
/// - C++ signature: `Entity GET_LAST_PED_IN_VEHICLE_SEAT(Entity p0, int p1)`
#[doc(alias = "GET_LAST_PED_IN_VEHICLE_SEAT")]
#[doc(alias = "GetLastPedInVehicleSeat")]
#[inline]
pub fn get_last_ped_in_vehicle_seat(p0: Entity, p1: i32) -> Entity {
    invoke(0x011502588BA7C4E6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::GET_NUMBER_OF_VEHICLE_COLOURS` — Native ID `0xED2A9000E44053EB` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetNumberOfVehicleColours`
/// - C++ signature: `int GET_NUMBER_OF_VEHICLE_COLOURS(Entity p0)`
#[doc(alias = "GET_NUMBER_OF_VEHICLE_COLOURS")]
#[doc(alias = "GetNumberOfVehicleColours")]
#[inline]
pub fn get_number_of_vehicle_colours(p0: Entity) -> i32 {
    invoke(0xED2A9000E44053EB, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_NUMBER_OF_VEHICLE_DOORS` — Native ID `0x187C68171888220C` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetNumberOfVehicleDoors`
/// - C++ signature: `int GET_NUMBER_OF_VEHICLE_DOORS(Entity p0)`
#[doc(alias = "GET_NUMBER_OF_VEHICLE_DOORS")]
#[doc(alias = "GetNumberOfVehicleDoors")]
#[inline]
pub fn get_number_of_vehicle_doors(p0: Entity) -> i32 {
    invoke(0x187C68171888220C, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_PED_IN_VEHICLE_SEAT` — Native ID `0x8F49AC9944BF22DD` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedInVehicleSeat`
/// - C++ signature: `Entity GET_PED_IN_VEHICLE_SEAT(Entity p0, int p1)`
#[doc(alias = "GET_PED_IN_VEHICLE_SEAT")]
#[doc(alias = "GetPedInVehicleSeat")]
#[inline]
pub fn get_ped_in_vehicle_seat(p0: Entity, p1: i32) -> Entity {
    invoke(0x8F49AC9944BF22DD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::GET_TRAIN_CARRIAGE` — Native ID `0xB3246CD32F04F6C5` (`corroborated`).
///
/// - FiveM Lua alias: `GetTrainCarriage`
/// - C++ signature: `Entity GET_TRAIN_CARRIAGE(Entity p0, int p1)`
#[doc(alias = "GET_TRAIN_CARRIAGE")]
#[doc(alias = "GetTrainCarriage")]
#[inline]
pub fn get_train_carriage(p0: Entity, p1: i32) -> Entity {
    invoke(0xB3246CD32F04F6C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::GET_VEHICLE_ACCELERATION` — Native ID `0xD4D958DC886674C1` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleAcceleration`
/// - C++ signature: `float GET_VEHICLE_ACCELERATION(Entity p0, int p1)`
#[doc(alias = "GET_VEHICLE_ACCELERATION")]
#[doc(alias = "GetVehicleAcceleration")]
#[inline]
pub fn get_vehicle_acceleration(p0: Entity, p1: i32) -> f32 {
    invoke(0xD4D958DC886674C1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::GET_VEHICLE_ATTACHED_TO_CARGOBOB` — Native ID `0xA6C187F86AE53D5F` (`inferred-high`).
///
/// - FiveM Lua alias: `GetVehicleAttachedToCargobob`
/// - C++ signature: `Entity GET_VEHICLE_ATTACHED_TO_CARGOBOB(Entity p0)`
#[doc(alias = "GET_VEHICLE_ATTACHED_TO_CARGOBOB")]
#[doc(alias = "GetVehicleAttachedToCargobob")]
#[inline]
pub fn get_vehicle_attached_to_cargobob(p0: Entity) -> Entity {
    invoke(0xA6C187F86AE53D5F, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_BODY_HEALTH` — Native ID `0x81CC3E91BDEEC47A` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleBodyHealth`
/// - C++ signature: `float GET_VEHICLE_BODY_HEALTH(Entity p0)`
#[doc(alias = "GET_VEHICLE_BODY_HEALTH")]
#[doc(alias = "GetVehicleBodyHealth")]
#[inline]
pub fn get_vehicle_body_health(p0: Entity) -> f32 {
    invoke(0x81CC3E91BDEEC47A, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_COLOURS` — Native ID `0x9CD285459F2C40F9` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleColours`
/// - C++ signature: `void GET_VEHICLE_COLOURS(Entity p0, Any p1, Any p2)`
#[doc(alias = "GET_VEHICLE_COLOURS")]
#[doc(alias = "GetVehicleColours")]
#[inline]
pub fn get_vehicle_colours(p0: Entity, p1: Any, p2: Any) {
    invoke(0x9CD285459F2C40F9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::GET_VEHICLE_DOORS_LOCKED_FOR_PLAYER` — Native ID `0xBE533EC3A71E2B6E` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleDoorsLockedForPlayer`
/// - C++ signature: `BOOL GET_VEHICLE_DOORS_LOCKED_FOR_PLAYER(Entity p0, Entity p1)`
#[doc(alias = "GET_VEHICLE_DOORS_LOCKED_FOR_PLAYER")]
#[doc(alias = "GetVehicleDoorsLockedForPlayer")]
#[inline]
pub fn get_vehicle_doors_locked_for_player(p0: Entity, p1: Entity) -> bool {
    invoke(0xBE533EC3A71E2B6E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::GET_VEHICLE_DOOR_LOCK_STATUS` — Native ID `0xB0DB962C379802EB` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleDoorLockStatus`
/// - C++ signature: `int GET_VEHICLE_DOOR_LOCK_STATUS(Entity p0)`
#[doc(alias = "GET_VEHICLE_DOOR_LOCK_STATUS")]
#[doc(alias = "GetVehicleDoorLockStatus")]
#[inline]
pub fn get_vehicle_door_lock_status(p0: Entity) -> i32 {
    invoke(0xB0DB962C379802EB, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_ENGINE_HEALTH` — Native ID `0xBC4DDF7E6F240053` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleEngineHealth`
/// - C++ signature: `float GET_VEHICLE_ENGINE_HEALTH(Entity p0)`
#[doc(alias = "GET_VEHICLE_ENGINE_HEALTH")]
#[doc(alias = "GetVehicleEngineHealth")]
#[inline]
pub fn get_vehicle_engine_health(p0: Entity) -> f32 {
    invoke(0xBC4DDF7E6F240053, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_ENVEFF_SCALE` — Native ID `0xC69FD0AC27EBDCDC` (`inferred-high`).
///
/// - FiveM Lua alias: `GetVehicleEnveffScale`
/// - C++ signature: `float GET_VEHICLE_ENVEFF_SCALE(Entity p0)`
#[doc(alias = "GET_VEHICLE_ENVEFF_SCALE")]
#[doc(alias = "GetVehicleEnveffScale")]
#[inline]
pub fn get_vehicle_enveff_scale(p0: Entity) -> f32 {
    invoke(0xC69FD0AC27EBDCDC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_ESTIMATED_MAX_SPEED` — Native ID `0x6EAD60F401AD0CBB` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleEstimatedMaxSpeed`
/// - C++ signature: `float GET_VEHICLE_ESTIMATED_MAX_SPEED(Entity p0)`
#[doc(alias = "GET_VEHICLE_ESTIMATED_MAX_SPEED")]
#[doc(alias = "GetVehicleEstimatedMaxSpeed")]
#[inline]
pub fn get_vehicle_estimated_max_speed(p0: Entity) -> f32 {
    invoke(0x6EAD60F401AD0CBB, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_INDIVIDUAL_DOOR_LOCK_STATUS` — Native ID `0xE972168150B97EF6` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleIndividualDoorLockStatus`
/// - C++ signature: `int GET_VEHICLE_INDIVIDUAL_DOOR_LOCK_STATUS(Entity p0, int p1)`
#[doc(alias = "GET_VEHICLE_INDIVIDUAL_DOOR_LOCK_STATUS")]
#[doc(alias = "GetVehicleIndividualDoorLockStatus")]
#[inline]
pub fn get_vehicle_individual_door_lock_status(p0: Entity, p1: i32) -> i32 {
    invoke(0xE972168150B97EF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::GET_VEHICLE_IS_DUMMY` — Native ID `0x34EC359184E16AE4` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleIsDummy`
/// - C++ signature: `BOOL GET_VEHICLE_IS_DUMMY(Any p0)`
#[doc(alias = "GET_VEHICLE_IS_DUMMY")]
#[doc(alias = "GetVehicleIsDummy")]
#[inline]
pub fn get_vehicle_is_dummy(p0: Any) -> bool {
    invoke(0x34EC359184E16AE4, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_LAYOUT_HASH` — Native ID `0xB9DE77E58B70307F` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleLayoutHash`
/// - C++ signature: `Hash GET_VEHICLE_LAYOUT_HASH(Entity p0)`
#[doc(alias = "GET_VEHICLE_LAYOUT_HASH")]
#[doc(alias = "GetVehicleLayoutHash")]
#[inline]
pub fn get_vehicle_layout_hash(p0: Entity) -> Hash {
    invoke(0xB9DE77E58B70307F, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_MAX_NUMBER_OF_PASSENGERS` — Native ID `0xEA19D1F9563AA0E3` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleMaxNumberOfPassengers`
/// - C++ signature: `int GET_VEHICLE_MAX_NUMBER_OF_PASSENGERS(Entity p0)`
#[doc(alias = "GET_VEHICLE_MAX_NUMBER_OF_PASSENGERS")]
#[doc(alias = "GetVehicleMaxNumberOfPassengers")]
#[inline]
pub fn get_vehicle_max_number_of_passengers(p0: Entity) -> i32 {
    invoke(0xEA19D1F9563AA0E3, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_MODEL_NUMBER_OF_SEATS` — Native ID `0x00C5E83C65A878C9` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleModelNumberOfSeats`
/// - C++ signature: `int GET_VEHICLE_MODEL_NUMBER_OF_SEATS(Hash p0)`
#[doc(alias = "GET_VEHICLE_MODEL_NUMBER_OF_SEATS")]
#[doc(alias = "GetVehicleModelNumberOfSeats")]
#[inline]
pub fn get_vehicle_model_number_of_seats(p0: Hash) -> i32 {
    invoke(0x00C5E83C65A878C9, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_NUMBER_OF_PASSENGERS` — Native ID `0x8832864DA60C0E9A` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleNumberOfPassengers`
/// - C++ signature: `int GET_VEHICLE_NUMBER_OF_PASSENGERS(Entity p0)`
#[doc(alias = "GET_VEHICLE_NUMBER_OF_PASSENGERS")]
#[doc(alias = "GetVehicleNumberOfPassengers")]
#[inline]
pub fn get_vehicle_number_of_passengers(p0: Entity) -> i32 {
    invoke(0x8832864DA60C0E9A, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_NUM_OF_BROKEN_LOOSEN_PARTS` — Native ID `0x44D7211106D733B8` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleNumOfBrokenLoosenParts`
/// - C++ signature: `float GET_VEHICLE_NUM_OF_BROKEN_LOOSEN_PARTS(Entity p0)`
#[doc(alias = "GET_VEHICLE_NUM_OF_BROKEN_LOOSEN_PARTS")]
#[doc(alias = "GetVehicleNumOfBrokenLoosenParts")]
#[inline]
pub fn get_vehicle_num_of_broken_loosen_parts(p0: Entity) -> f32 {
    invoke(0x44D7211106D733B8, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_NUM_OF_BROKEN_OFF_PARTS` — Native ID `0x0C94A506AA60A6C2` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleNumOfBrokenOffParts`
/// - C++ signature: `int GET_VEHICLE_NUM_OF_BROKEN_OFF_PARTS(Entity p0)`
#[doc(alias = "GET_VEHICLE_NUM_OF_BROKEN_OFF_PARTS")]
#[doc(alias = "GetVehicleNumOfBrokenOffParts")]
#[inline]
pub fn get_vehicle_num_of_broken_off_parts(p0: Entity) -> i32 {
    invoke(0x0C94A506AA60A6C2, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_PETROL_TANK_HEALTH` — Native ID `0x92AF6741E1A564CA` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehiclePetrolTankHealth`
/// - C++ signature: `float GET_VEHICLE_PETROL_TANK_HEALTH(Entity p0)`
#[doc(alias = "GET_VEHICLE_PETROL_TANK_HEALTH")]
#[doc(alias = "GetVehiclePetrolTankHealth")]
#[inline]
pub fn get_vehicle_petrol_tank_health(p0: Entity) -> f32 {
    invoke(0x92AF6741E1A564CA, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_PLATE_TYPE` — Native ID `0x326D86CE4371B078` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehiclePlateType`
/// - C++ signature: `Hash GET_VEHICLE_PLATE_TYPE(Entity p0)`
#[doc(alias = "GET_VEHICLE_PLATE_TYPE")]
#[doc(alias = "GetVehiclePlateType")]
#[inline]
pub fn get_vehicle_plate_type(p0: Entity) -> Hash {
    invoke(0x326D86CE4371B078, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::GET_VEHICLE_TRAILER_VEHICLE` — Native ID `0x613CF8BE307985DC` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleTrailerVehicle`
/// - C++ signature: `BOOL GET_VEHICLE_TRAILER_VEHICLE(Entity p0, Any p1)`
#[doc(alias = "GET_VEHICLE_TRAILER_VEHICLE")]
#[doc(alias = "GetVehicleTrailerVehicle")]
#[inline]
pub fn get_vehicle_trailer_vehicle(p0: Entity, p1: Any) -> bool {
    invoke(0x613CF8BE307985DC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::GET_VEHICLE_TYRES_CAN_BURST` — Native ID `0x04A118052839F2CC` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleTyresCanBurst`
/// - C++ signature: `BOOL GET_VEHICLE_TYRES_CAN_BURST(Entity p0)`
#[doc(alias = "GET_VEHICLE_TYRES_CAN_BURST")]
#[doc(alias = "GetVehicleTyresCanBurst")]
#[inline]
pub fn get_vehicle_tyres_can_burst(p0: Entity) -> bool {
    invoke(0x04A118052839F2CC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::HAS_INSTANT_FILL_VEHICLE_POPULATION_FINISHED` — Native ID `0xA1E703CED8FE2FE2` (`corroborated`).
///
/// - FiveM Lua alias: `HasInstantFillVehiclePopulationFinished`
/// - C++ signature: `BOOL HAS_INSTANT_FILL_VEHICLE_POPULATION_FINISHED()`
#[doc(alias = "HAS_INSTANT_FILL_VEHICLE_POPULATION_FINISHED")]
#[doc(alias = "HasInstantFillVehiclePopulationFinished")]
#[inline]
pub fn has_instant_fill_vehicle_population_finished() -> bool {
    invoke(0xA1E703CED8FE2FE2, |_| {})
}

/// `VEHICLE::HAS_VEHICLE_ASSET_LOADED` — Native ID `0xB436EC3746CA0CEA` (`corroborated`).
///
/// - FiveM Lua alias: `HasVehicleAssetLoaded`
/// - C++ signature: `BOOL HAS_VEHICLE_ASSET_LOADED(int p0)`
#[doc(alias = "HAS_VEHICLE_ASSET_LOADED")]
#[doc(alias = "HasVehicleAssetLoaded")]
#[inline]
pub fn has_vehicle_asset_loaded(p0: i32) -> bool {
    invoke(0xB436EC3746CA0CEA, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::INSTANTLY_FILL_VEHICLE_POPULATION` — Native ID `0xCFD94ED0E00FF24B` (`corroborated`).
///
/// - FiveM Lua alias: `InstantlyFillVehiclePopulation`
/// - C++ signature: `void INSTANTLY_FILL_VEHICLE_POPULATION()`
#[doc(alias = "INSTANTLY_FILL_VEHICLE_POPULATION")]
#[doc(alias = "InstantlyFillVehiclePopulation")]
#[inline]
pub fn instantly_fill_vehicle_population() {
    invoke(0xCFD94ED0E00FF24B, |_| {})
}

/// `VEHICLE::IS_ENTITY_ATTACHED_TO_HANDLER_FRAME` — Native ID `0x1248DF544D54C642` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsEntityAttachedToHandlerFrame`
/// - C++ signature: `BOOL IS_ENTITY_ATTACHED_TO_HANDLER_FRAME(Entity p0, Entity p1)`
#[doc(alias = "IS_ENTITY_ATTACHED_TO_HANDLER_FRAME")]
#[doc(alias = "IsEntityAttachedToHandlerFrame")]
#[inline]
pub fn is_entity_attached_to_handler_frame(p0: Entity, p1: Entity) -> bool {
    invoke(0x1248DF544D54C642, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::IS_ENTRY_POINT_FOR_SEAT_CLEAR` — Native ID `0x0B5C14A87F22334D` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntryPointForSeatClear`
/// - C++ signature: `BOOL IS_ENTRY_POINT_FOR_SEAT_CLEAR(Entity p0, Entity p1, int p2, BOOL p3, BOOL p4)`
#[doc(alias = "IS_ENTRY_POINT_FOR_SEAT_CLEAR")]
#[doc(alias = "IsEntryPointForSeatClear")]
#[inline]
pub fn is_entry_point_for_seat_clear(p0: Entity, p1: Entity, p2: i32, p3: bool, p4: bool) -> bool {
    invoke(0x0B5C14A87F22334D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::IS_HELI_PART_BROKEN` — Native ID `0x573F05454566636A` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsHeliPartBroken`
/// - C++ signature: `BOOL IS_HELI_PART_BROKEN(Entity p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "IS_HELI_PART_BROKEN")]
#[doc(alias = "IsHeliPartBroken")]
#[inline]
pub fn is_heli_part_broken(p0: Entity, p1: bool, p2: bool, p3: bool) -> bool {
    invoke(0x573F05454566636A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::IS_THIS_MODEL_A_BOAT` — Native ID `0xA48BC4EA86630383` (`corroborated`).
///
/// - FiveM Lua alias: `IsThisModelABoat`
/// - C++ signature: `BOOL IS_THIS_MODEL_A_BOAT(Hash p0)`
#[doc(alias = "IS_THIS_MODEL_A_BOAT")]
#[doc(alias = "IsThisModelABoat")]
#[inline]
pub fn is_this_model_a_boat(p0: Hash) -> bool {
    invoke(0xA48BC4EA86630383, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_THIS_MODEL_A_TRAIN` — Native ID `0x3E120E8B03F73707` (`corroborated`).
///
/// - FiveM Lua alias: `IsThisModelATrain`
/// - C++ signature: `BOOL IS_THIS_MODEL_A_TRAIN(Hash p0)`
#[doc(alias = "IS_THIS_MODEL_A_TRAIN")]
#[doc(alias = "IsThisModelATrain")]
#[inline]
pub fn is_this_model_a_train(p0: Hash) -> bool {
    invoke(0x3E120E8B03F73707, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_ALARM_ACTIVATED` — Native ID `0xBADBA0A62170658B` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleAlarmActivated`
/// - C++ signature: `BOOL IS_VEHICLE_ALARM_ACTIVATED(Entity p0)`
#[doc(alias = "IS_VEHICLE_ALARM_ACTIVATED")]
#[doc(alias = "IsVehicleAlarmActivated")]
#[inline]
pub fn is_vehicle_alarm_activated(p0: Entity) -> bool {
    invoke(0xBADBA0A62170658B, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_A_CONVERTIBLE` — Native ID `0x4393C2F18484220C` (`inferred-high`).
///
/// - FiveM Lua alias: `IsVehicleAConvertible`
/// - C++ signature: `BOOL IS_VEHICLE_A_CONVERTIBLE(Entity p0, BOOL p1)`
#[doc(alias = "IS_VEHICLE_A_CONVERTIBLE")]
#[doc(alias = "IsVehicleAConvertible")]
#[inline]
pub fn is_vehicle_a_convertible(p0: Entity, p1: bool) -> bool {
    invoke(0x4393C2F18484220C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::IS_VEHICLE_DOOR_FULLY_OPEN` — Native ID `0xC3856EF8851E6EEB` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleDoorFullyOpen`
/// - C++ signature: `BOOL IS_VEHICLE_DOOR_FULLY_OPEN(Entity p0, int p1)`
#[doc(alias = "IS_VEHICLE_DOOR_FULLY_OPEN")]
#[doc(alias = "IsVehicleDoorFullyOpen")]
#[inline]
pub fn is_vehicle_door_fully_open(p0: Entity, p1: i32) -> bool {
    invoke(0xC3856EF8851E6EEB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::IS_VEHICLE_DRIVEABLE` — Native ID `0xF09D8C864792D64E` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleDriveable`
/// - C++ signature: `BOOL IS_VEHICLE_DRIVEABLE(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "IS_VEHICLE_DRIVEABLE")]
#[doc(alias = "IsVehicleDriveable")]
#[inline]
pub fn is_vehicle_driveable(p0: Entity, p1: bool, p2: bool) -> bool {
    invoke(0xF09D8C864792D64E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::IS_VEHICLE_EXTRA_TURNED_ON` — Native ID `0xDAE82BAE3137EEBD` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleExtraTurnedOn`
/// - C++ signature: `BOOL IS_VEHICLE_EXTRA_TURNED_ON(Entity p0, int p1)`
#[doc(alias = "IS_VEHICLE_EXTRA_TURNED_ON")]
#[doc(alias = "IsVehicleExtraTurnedOn")]
#[inline]
pub fn is_vehicle_extra_turned_on(p0: Entity, p1: i32) -> bool {
    invoke(0xDAE82BAE3137EEBD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::IS_VEHICLE_IN_BURNOUT` — Native ID `0x03F9F3B7C0AFD657` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleInBurnout`
/// - C++ signature: `BOOL IS_VEHICLE_IN_BURNOUT(Entity p0)`
#[doc(alias = "IS_VEHICLE_IN_BURNOUT")]
#[doc(alias = "IsVehicleInBurnout")]
#[inline]
pub fn is_vehicle_in_burnout(p0: Entity) -> bool {
    invoke(0x03F9F3B7C0AFD657, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_MODEL` — Native ID `0x385DDBAAFFBA5AB1` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleModel`
/// - C++ signature: `BOOL IS_VEHICLE_MODEL(Entity p0, Hash p1)`
#[doc(alias = "IS_VEHICLE_MODEL")]
#[doc(alias = "IsVehicleModel")]
#[inline]
pub fn is_vehicle_model(p0: Entity, p1: Hash) -> bool {
    invoke(0x385DDBAAFFBA5AB1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::IS_VEHICLE_ON_ALL_WHEELS` — Native ID `0xD69AB11FF2A2EE6A` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleOnAllWheels`
/// - C++ signature: `BOOL IS_VEHICLE_ON_ALL_WHEELS(Entity p0)`
#[doc(alias = "IS_VEHICLE_ON_ALL_WHEELS")]
#[doc(alias = "IsVehicleOnAllWheels")]
#[inline]
pub fn is_vehicle_on_all_wheels(p0: Entity) -> bool {
    invoke(0xD69AB11FF2A2EE6A, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_SEAT_FREE` — Native ID `0x355B131B1FAD3E4E` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleSeatFree`
/// - C++ signature: `BOOL IS_VEHICLE_SEAT_FREE(Entity p0, int p1)`
#[doc(alias = "IS_VEHICLE_SEAT_FREE")]
#[doc(alias = "IsVehicleSeatFree")]
#[inline]
pub fn is_vehicle_seat_free(p0: Entity, p1: i32) -> bool {
    invoke(0x355B131B1FAD3E4E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::IS_VEHICLE_SIREN_AUDIO_ON` — Native ID `0xC32047AEEAF9E21B` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleSirenAudioOn`
/// - C++ signature: `BOOL IS_VEHICLE_SIREN_AUDIO_ON(Entity p0)`
#[doc(alias = "IS_VEHICLE_SIREN_AUDIO_ON")]
#[doc(alias = "IsVehicleSirenAudioOn")]
#[inline]
pub fn is_vehicle_siren_audio_on(p0: Entity) -> bool {
    invoke(0xC32047AEEAF9E21B, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_SIREN_ON` — Native ID `0x2BD8340A7E0612F6` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleSirenOn`
/// - C++ signature: `BOOL IS_VEHICLE_SIREN_ON(Entity p0)`
#[doc(alias = "IS_VEHICLE_SIREN_ON")]
#[doc(alias = "IsVehicleSirenOn")]
#[inline]
pub fn is_vehicle_siren_on(p0: Entity) -> bool {
    invoke(0x2BD8340A7E0612F6, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_SPRAYABLE` — Native ID `0x72A056E47F0055EC` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleSprayable`
/// - C++ signature: `BOOL IS_VEHICLE_SPRAYABLE(Entity p0)`
#[doc(alias = "IS_VEHICLE_SPRAYABLE")]
#[doc(alias = "IsVehicleSprayable")]
#[inline]
pub fn is_vehicle_sprayable(p0: Entity) -> bool {
    invoke(0x72A056E47F0055EC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_STOLEN` — Native ID `0x14E9193CDDCCA2CF` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleStolen`
/// - C++ signature: `BOOL IS_VEHICLE_STOLEN(Entity p0)`
#[doc(alias = "IS_VEHICLE_STOLEN")]
#[doc(alias = "IsVehicleStolen")]
#[inline]
pub fn is_vehicle_stolen(p0: Entity) -> bool {
    invoke(0x14E9193CDDCCA2CF, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_STOPPED` — Native ID `0x8CECADBE873CCEE5` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleStopped`
/// - C++ signature: `BOOL IS_VEHICLE_STOPPED(Entity p0)`
#[doc(alias = "IS_VEHICLE_STOPPED")]
#[doc(alias = "IsVehicleStopped")]
#[inline]
pub fn is_vehicle_stopped(p0: Entity) -> bool {
    invoke(0x8CECADBE873CCEE5, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_STOPPED_AT_TRAFFIC_LIGHTS` — Native ID `0xA6F8F9EADD35F464` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleStoppedAtTrafficLights`
/// - C++ signature: `BOOL IS_VEHICLE_STOPPED_AT_TRAFFIC_LIGHTS(Entity p0)`
#[doc(alias = "IS_VEHICLE_STOPPED_AT_TRAFFIC_LIGHTS")]
#[doc(alias = "IsVehicleStoppedAtTrafficLights")]
#[inline]
pub fn is_vehicle_stopped_at_traffic_lights(p0: Entity) -> bool {
    invoke(0xA6F8F9EADD35F464, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_STUCK_ON_ROOF` — Native ID `0x7A7FC329F4A12926` (`inferred-high`).
///
/// - FiveM Lua alias: `IsVehicleStuckOnRoof`
/// - C++ signature: `BOOL IS_VEHICLE_STUCK_ON_ROOF(Entity p0)`
#[doc(alias = "IS_VEHICLE_STUCK_ON_ROOF")]
#[doc(alias = "IsVehicleStuckOnRoof")]
#[inline]
pub fn is_vehicle_stuck_on_roof(p0: Entity) -> bool {
    invoke(0x7A7FC329F4A12926, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_STUCK_TIMER_UP` — Native ID `0x6C6AFC3AE54568AC` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleStuckTimerUp`
/// - C++ signature: `BOOL IS_VEHICLE_STUCK_TIMER_UP(Entity p0, int p1, int p2)`
#[doc(alias = "IS_VEHICLE_STUCK_TIMER_UP")]
#[doc(alias = "IsVehicleStuckTimerUp")]
#[inline]
pub fn is_vehicle_stuck_timer_up(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x6C6AFC3AE54568AC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::IS_VEHICLE_TYRE_BURST` — Native ID `0x0522993D57192214` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleTyreBurst`
/// - C++ signature: `BOOL IS_VEHICLE_TYRE_BURST(Entity p0, int p1, BOOL p2)`
#[doc(alias = "IS_VEHICLE_TYRE_BURST")]
#[doc(alias = "IsVehicleTyreBurst")]
#[inline]
pub fn is_vehicle_tyre_burst(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0x0522993D57192214, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::IS_VEHICLE_WEAPON_DISABLED` — Native ID `0x8153E3B13D5ED0D2` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleWeaponDisabled`
/// - C++ signature: `BOOL IS_VEHICLE_WEAPON_DISABLED(Entity p0)`
#[doc(alias = "IS_VEHICLE_WEAPON_DISABLED")]
#[doc(alias = "IsVehicleWeaponDisabled")]
#[inline]
pub fn is_vehicle_weapon_disabled(p0: Entity) -> bool {
    invoke(0x8153E3B13D5ED0D2, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::IS_VEHICLE_WINDOW_INTACT` — Native ID `0xC1FA4ED3F186EF59` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleWindowIntact`
/// - C++ signature: `BOOL IS_VEHICLE_WINDOW_INTACT(Entity p0, int p1)`
#[doc(alias = "IS_VEHICLE_WINDOW_INTACT")]
#[doc(alias = "IsVehicleWindowIntact")]
#[inline]
pub fn is_vehicle_window_intact(p0: Entity, p1: i32) -> bool {
    invoke(0xC1FA4ED3F186EF59, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::IS_VEHICLE_WRECKED` — Native ID `0x3F617F44825B0699` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsVehicleWrecked`
/// - C++ signature: `BOOL IS_VEHICLE_WRECKED(Entity p0)`
#[doc(alias = "IS_VEHICLE_WRECKED")]
#[doc(alias = "IsVehicleWrecked")]
#[inline]
pub fn is_vehicle_wrecked(p0: Entity) -> bool {
    invoke(0x3F617F44825B0699, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::LOWER_FORKLIFT_FORKS` — Native ID `0x5B0D1BD10525D76C` (`inferred-medium`).
///
/// - FiveM Lua alias: `LowerForkliftForks`
/// - C++ signature: `void LOWER_FORKLIFT_FORKS(Entity p0)`
#[doc(alias = "LOWER_FORKLIFT_FORKS")]
#[doc(alias = "LowerForkliftForks")]
#[inline]
pub fn lower_forklift_forks(p0: Entity) {
    invoke(0x5B0D1BD10525D76C, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::MODIFY_VEHICLE_TOP_SPEED` — Native ID `0x8B353295CA526C73` (`corroborated`).
///
/// - FiveM Lua alias: `ModifyVehicleTopSpeed`
/// - C++ signature: `void MODIFY_VEHICLE_TOP_SPEED(Entity p0, float p1)`
#[doc(alias = "MODIFY_VEHICLE_TOP_SPEED")]
#[doc(alias = "ModifyVehicleTopSpeed")]
#[inline]
pub fn modify_vehicle_top_speed(p0: Entity, p1: f32) {
    invoke(0x8B353295CA526C73, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::REMOVE_VEHICLE_ASSET` — Native ID `0xA4C70A527775B198` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveVehicleAsset`
/// - C++ signature: `void REMOVE_VEHICLE_ASSET(int p0)`
#[doc(alias = "REMOVE_VEHICLE_ASSET")]
#[doc(alias = "RemoveVehicleAsset")]
#[inline]
pub fn remove_vehicle_asset(p0: i32) {
    invoke(0xA4C70A527775B198, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::REMOVE_VEHICLE_COMBAT_AVOIDANCE_AREA` — Native ID `0xBCFFB9AACDAD9EAE` (`inferred-medium`).
///
/// - FiveM Lua alias: `RemoveVehicleCombatAvoidanceArea`
/// - C++ signature: `void REMOVE_VEHICLE_COMBAT_AVOIDANCE_AREA(int p0)`
#[doc(alias = "REMOVE_VEHICLE_COMBAT_AVOIDANCE_AREA")]
#[doc(alias = "RemoveVehicleCombatAvoidanceArea")]
#[inline]
pub fn remove_vehicle_combat_avoidance_area(p0: i32) {
    invoke(0xBCFFB9AACDAD9EAE, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::REMOVE_VEHICLE_WINDOW` — Native ID `0xEA0D220E8BA0EA5D` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveVehicleWindow`
/// - C++ signature: `void REMOVE_VEHICLE_WINDOW(Entity p0, int p1)`
#[doc(alias = "REMOVE_VEHICLE_WINDOW")]
#[doc(alias = "RemoveVehicleWindow")]
#[inline]
pub fn remove_vehicle_window(p0: Entity, p1: i32) {
    invoke(0xEA0D220E8BA0EA5D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::REQUEST_VEHICLE_ASSET` — Native ID `0xB9F054C57E5EA7EE` (`corroborated`).
///
/// - FiveM Lua alias: `RequestVehicleAsset`
/// - C++ signature: `void REQUEST_VEHICLE_ASSET(Hash p0, int p1)`
#[doc(alias = "REQUEST_VEHICLE_ASSET")]
#[doc(alias = "RequestVehicleAsset")]
#[inline]
pub fn request_vehicle_asset(p0: Hash, p1: i32) {
    invoke(0xB9F054C57E5EA7EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::REQUEST_VEHICLE_HIGH_DETAIL_MODEL` — Native ID `0x742DDCA87B47E108` (`corroborated`).
///
/// - FiveM Lua alias: `RequestVehicleHighDetailModel`
/// - C++ signature: `void REQUEST_VEHICLE_HIGH_DETAIL_MODEL(Entity p0)`
#[doc(alias = "REQUEST_VEHICLE_HIGH_DETAIL_MODEL")]
#[doc(alias = "RequestVehicleHighDetailModel")]
#[inline]
pub fn request_vehicle_high_detail_model(p0: Entity) {
    invoke(0x742DDCA87B47E108, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::RESET_VEHICLE_STUCK_TIMER` — Native ID `0x70827749DCD674B9` (`corroborated`).
///
/// - FiveM Lua alias: `ResetVehicleStuckTimer`
/// - C++ signature: `void RESET_VEHICLE_STUCK_TIMER(Entity p0, int p1)`
#[doc(alias = "RESET_VEHICLE_STUCK_TIMER")]
#[doc(alias = "ResetVehicleStuckTimer")]
#[inline]
pub fn reset_vehicle_stuck_timer(p0: Entity, p1: i32) {
    invoke(0x70827749DCD674B9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::RESET_VEHICLE_WHEELS` — Native ID `0x2D591A002FDD2F1D` (`inferred-medium`).
///
/// - FiveM Lua alias: `ResetVehicleWheels`
/// - C++ signature: `void RESET_VEHICLE_WHEELS(Entity p0, BOOL p1)`
#[doc(alias = "RESET_VEHICLE_WHEELS")]
#[doc(alias = "ResetVehicleWheels")]
#[inline]
pub fn reset_vehicle_wheels(p0: Entity, p1: bool) {
    invoke(0x2D591A002FDD2F1D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::ROLL_DOWN_WINDOW` — Native ID `0x295C2A6C00FD3840` (`inferred-medium`).
///
/// - FiveM Lua alias: `RollDownWindow`
/// - C++ signature: `void ROLL_DOWN_WINDOW(Entity p0, int p1)`
#[doc(alias = "ROLL_DOWN_WINDOW")]
#[doc(alias = "RollDownWindow")]
#[inline]
pub fn roll_down_window(p0: Entity, p1: i32) {
    invoke(0x295C2A6C00FD3840, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::ROLL_DOWN_WINDOWS` — Native ID `0x96BAA334B9DDFC73` (`inferred-medium`).
///
/// - FiveM Lua alias: `RollDownWindows`
/// - C++ signature: `void ROLL_DOWN_WINDOWS(Entity p0)`
#[doc(alias = "ROLL_DOWN_WINDOWS")]
#[doc(alias = "RollDownWindows")]
#[inline]
pub fn roll_down_windows(p0: Entity) {
    invoke(0x96BAA334B9DDFC73, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::ROLL_UP_WINDOW` — Native ID `0xDA11EA31D6B94BA3` (`inferred-medium`).
///
/// - FiveM Lua alias: `RollUpWindow`
/// - C++ signature: `void ROLL_UP_WINDOW(Entity p0, int p1)`
#[doc(alias = "ROLL_UP_WINDOW")]
#[doc(alias = "RollUpWindow")]
#[inline]
pub fn roll_up_window(p0: Entity, p1: i32) {
    invoke(0xDA11EA31D6B94BA3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_ALLOW_VEHICLE_EXPLODES_ON_CONTACT` — Native ID `0x12821C6072CDCF5F` (`corroborated`).
///
/// - FiveM Lua alias: `SetAllowVehicleExplodesOnContact`
/// - C++ signature: `void SET_ALLOW_VEHICLE_EXPLODES_ON_CONTACT(Entity p0, BOOL p1)`
#[doc(alias = "SET_ALLOW_VEHICLE_EXPLODES_ON_CONTACT")]
#[doc(alias = "SetAllowVehicleExplodesOnContact")]
#[inline]
pub fn set_allow_vehicle_explodes_on_contact(p0: Entity, p1: bool) {
    invoke(0x12821C6072CDCF5F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_ALL_VEHICLE_GENERATORS_ACTIVE` — Native ID `0x775FD3DBC2A69191` (`corroborated`).
///
/// - FiveM Lua alias: `SetAllVehicleGeneratorsActive`
/// - C++ signature: `void SET_ALL_VEHICLE_GENERATORS_ACTIVE()`
#[doc(alias = "SET_ALL_VEHICLE_GENERATORS_ACTIVE")]
#[doc(alias = "SetAllVehicleGeneratorsActive")]
#[inline]
pub fn set_all_vehicle_generators_active() {
    invoke(0x775FD3DBC2A69191, |_| {})
}

/// `VEHICLE::SET_ALL_VEHICLE_GENERATORS_ACTIVE_IN_AREA` — Native ID `0x62AF3F33444ECB04` (`corroborated`).
///
/// - FiveM Lua alias: `SetAllVehicleGeneratorsActiveInArea`
/// - C++ signature: `void SET_ALL_VEHICLE_GENERATORS_ACTIVE_IN_AREA(Vector3 p0, Vector3 p1, BOOL p2, BOOL p3)`
#[doc(alias = "SET_ALL_VEHICLE_GENERATORS_ACTIVE_IN_AREA")]
#[doc(alias = "SetAllVehicleGeneratorsActiveInArea")]
#[inline]
pub fn set_all_vehicle_generators_active_in_area(p0: Vector3, p1: Vector3, p2: bool, p3: bool) {
    invoke(0x62AF3F33444ECB04, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::SET_AMBIENT_VEHICLE_RANGE_MULTIPLIER_THIS_FRAME` — Native ID `0xFA3FF61B2CBDA50C` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetAmbientVehicleRangeMultiplierThisFrame`
/// - C++ signature: `void SET_AMBIENT_VEHICLE_RANGE_MULTIPLIER_THIS_FRAME(float p0)`
#[doc(alias = "SET_AMBIENT_VEHICLE_RANGE_MULTIPLIER_THIS_FRAME")]
#[doc(alias = "SetAmbientVehicleRangeMultiplierThisFrame")]
#[inline]
pub fn set_ambient_vehicle_range_multiplier_this_frame(p0: f32) {
    invoke(0xFA3FF61B2CBDA50C, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_BOAT_ANCHOR` — Native ID `0xFA46D9A65154FBB0` (`corroborated`).
///
/// - FiveM Lua alias: `SetBoatAnchor`
/// - C++ signature: `void SET_BOAT_ANCHOR(Entity p0, BOOL p1)`
#[doc(alias = "SET_BOAT_ANCHOR")]
#[doc(alias = "SetBoatAnchor")]
#[inline]
pub fn set_boat_anchor(p0: Entity, p1: bool) {
    invoke(0xFA46D9A65154FBB0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_BOAT_DISABLE_AVOIDANCE` — Native ID `0xC680D1B468E61AB3` (`inferred-high`).
///
/// - FiveM Lua alias: `SetBoatDisableAvoidance`
/// - C++ signature: `void SET_BOAT_DISABLE_AVOIDANCE(Entity p0, BOOL p1)`
#[doc(alias = "SET_BOAT_DISABLE_AVOIDANCE")]
#[doc(alias = "SetBoatDisableAvoidance")]
#[inline]
pub fn set_boat_disable_avoidance(p0: Entity, p1: bool) {
    invoke(0xC680D1B468E61AB3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_BOAT_IGNORE_LAND_PROBES` — Native ID `0x5CFCF7E3AD0088ED` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetBoatIgnoreLandProbes`
/// - C++ signature: `void SET_BOAT_IGNORE_LAND_PROBES(Entity p0, BOOL p1)`
#[doc(alias = "SET_BOAT_IGNORE_LAND_PROBES")]
#[doc(alias = "SetBoatIgnoreLandProbes")]
#[inline]
pub fn set_boat_ignore_land_probes(p0: Entity, p1: bool) {
    invoke(0x5CFCF7E3AD0088ED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_BOAT_LOW_LOD_ANCHOR_DISTANCE` — Native ID `0xAAF295601CD9EACD` (`corroborated`).
///
/// - FiveM Lua alias: `SetBoatLowLodAnchorDistance`
/// - C++ signature: `void SET_BOAT_LOW_LOD_ANCHOR_DISTANCE(Entity p0, float p1)`
#[doc(alias = "SET_BOAT_LOW_LOD_ANCHOR_DISTANCE")]
#[doc(alias = "SetBoatLowLodAnchorDistance")]
#[inline]
pub fn set_boat_low_lod_anchor_distance(p0: Entity, p1: f32) {
    invoke(0xAAF295601CD9EACD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_BOAT_REMAINS_ANCHORED_WHILE_PLAYER_IS_DRIVER` — Native ID `0xFA65C858D7988E0C` (`corroborated`).
///
/// - FiveM Lua alias: `SetBoatRemainsAnchoredWhilePlayerIsDriver`
/// - C++ signature: `void SET_BOAT_REMAINS_ANCHORED_WHILE_PLAYER_IS_DRIVER(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_BOAT_REMAINS_ANCHORED_WHILE_PLAYER_IS_DRIVER")]
#[doc(alias = "SetBoatRemainsAnchoredWhilePlayerIsDriver")]
#[inline]
pub fn set_boat_remains_anchored_while_player_is_driver(p0: Entity, p1: bool, p2: bool) {
    invoke(0xFA65C858D7988E0C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_BOAT_SINKS_WHEN_WRECKED` — Native ID `0x5FEE15E29D592CE8` (`corroborated`).
///
/// - FiveM Lua alias: `SetBoatSinksWhenWrecked`
/// - C++ signature: `void SET_BOAT_SINKS_WHEN_WRECKED(Entity p0, BOOL p1)`
#[doc(alias = "SET_BOAT_SINKS_WHEN_WRECKED")]
#[doc(alias = "SetBoatSinksWhenWrecked")]
#[inline]
pub fn set_boat_sinks_when_wrecked(p0: Entity, p1: bool) {
    invoke(0x5FEE15E29D592CE8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_CAN_ADJUST_GROUND_CLEARANCE` — Native ID `0x12BF570B582320B2` (`corroborated`).
///
/// - FiveM Lua alias: `SetCanAdjustGroundClearance`
/// - C++ signature: `void SET_CAN_ADJUST_GROUND_CLEARANCE(Entity p0, BOOL p1)`
#[doc(alias = "SET_CAN_ADJUST_GROUND_CLEARANCE")]
#[doc(alias = "SetCanAdjustGroundClearance")]
#[inline]
pub fn set_can_adjust_ground_clearance(p0: Entity, p1: bool) {
    invoke(0x12BF570B582320B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_DISABLE_RANDOM_TRAINS_THIS_FRAME` — Native ID `0x178990082BD779FC` (`corroborated`).
///
/// - FiveM Lua alias: `SetDisableRandomTrainsThisFrame`
/// - C++ signature: `void SET_DISABLE_RANDOM_TRAINS_THIS_FRAME(BOOL p0)`
#[doc(alias = "SET_DISABLE_RANDOM_TRAINS_THIS_FRAME")]
#[doc(alias = "SetDisableRandomTrainsThisFrame")]
#[inline]
pub fn set_disable_random_trains_this_frame(p0: bool) {
    invoke(0x178990082BD779FC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_DISABLE_SUPERDUMMY` — Native ID `0x2646BDFDE8E92878` (`corroborated`).
///
/// - FiveM Lua alias: `SetDisableSuperdummy`
/// - C++ signature: `void SET_DISABLE_SUPERDUMMY(Entity p0, BOOL p1)`
#[doc(alias = "SET_DISABLE_SUPERDUMMY")]
#[doc(alias = "SetDisableSuperdummy")]
#[inline]
pub fn set_disable_superdummy(p0: Entity, p1: bool) {
    invoke(0x2646BDFDE8E92878, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_DISABLE_VEHICLE_ENGINE_FIRES` — Native ID `0xD4F946A12EB911A0` (`corroborated`).
///
/// - FiveM Lua alias: `SetDisableVehicleEngineFires`
/// - C++ signature: `void SET_DISABLE_VEHICLE_ENGINE_FIRES(Entity p0, BOOL p1)`
#[doc(alias = "SET_DISABLE_VEHICLE_ENGINE_FIRES")]
#[doc(alias = "SetDisableVehicleEngineFires")]
#[inline]
pub fn set_disable_vehicle_engine_fires(p0: Entity, p1: bool) {
    invoke(0xD4F946A12EB911A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_DISABLE_VEHICLE_PETROL_TANK_DAMAGE` — Native ID `0x5DFFE3EBA86A0418` (`corroborated`).
///
/// - FiveM Lua alias: `SetDisableVehiclePetrolTankDamage`
/// - C++ signature: `void SET_DISABLE_VEHICLE_PETROL_TANK_DAMAGE(Entity p0, BOOL p1)`
#[doc(alias = "SET_DISABLE_VEHICLE_PETROL_TANK_DAMAGE")]
#[doc(alias = "SetDisableVehiclePetrolTankDamage")]
#[inline]
pub fn set_disable_vehicle_petrol_tank_damage(p0: Entity, p1: bool) {
    invoke(0x5DFFE3EBA86A0418, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_DISABLE_VEHICLE_PETROL_TANK_FIRES` — Native ID `0xE64FB50048F67954` (`corroborated`).
///
/// - FiveM Lua alias: `SetDisableVehiclePetrolTankFires`
/// - C++ signature: `void SET_DISABLE_VEHICLE_PETROL_TANK_FIRES(Entity p0, BOOL p1)`
#[doc(alias = "SET_DISABLE_VEHICLE_PETROL_TANK_FIRES")]
#[doc(alias = "SetDisableVehiclePetrolTankFires")]
#[inline]
pub fn set_disable_vehicle_petrol_tank_fires(p0: Entity, p1: bool) {
    invoke(0xE64FB50048F67954, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_DONT_ALLOW_PLAYER_TO_ENTER_VEHICLE_IF_LOCKED_FOR_PLAYER` — Native ID `0x36FC48F69C23E0DD` (`corroborated`).
///
/// - FiveM Lua alias: `SetDontAllowPlayerToEnterVehicleIfLockedForPlayer`
/// - C++ signature: `void SET_DONT_ALLOW_PLAYER_TO_ENTER_VEHICLE_IF_LOCKED_FOR_PLAYER(Entity p0, BOOL p1)`
#[doc(alias = "SET_DONT_ALLOW_PLAYER_TO_ENTER_VEHICLE_IF_LOCKED_FOR_PLAYER")]
#[doc(alias = "SetDontAllowPlayerToEnterVehicleIfLockedForPlayer")]
#[inline]
pub fn set_dont_allow_player_to_enter_vehicle_if_locked_for_player(p0: Entity, p1: bool) {
    invoke(0x36FC48F69C23E0DD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_DOOR_ALLOWED_TO_BE_BROKEN_OFF` — Native ID `0xBDD07FB3F7E04629` (`corroborated`).
///
/// - FiveM Lua alias: `SetDoorAllowedToBeBrokenOff`
/// - C++ signature: `void SET_DOOR_ALLOWED_TO_BE_BROKEN_OFF(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_DOOR_ALLOWED_TO_BE_BROKEN_OFF")]
#[doc(alias = "SetDoorAllowedToBeBrokenOff")]
#[inline]
pub fn set_door_allowed_to_be_broken_off(p0: Entity, p1: i32, p2: bool) {
    invoke(0xBDD07FB3F7E04629, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_ENABLE_VEHICLE_SLIPSTREAMING` — Native ID `0x20D901CF8C0E1B09` (`corroborated`).
///
/// - FiveM Lua alias: `SetEnableVehicleSlipstreaming`
/// - C++ signature: `void SET_ENABLE_VEHICLE_SLIPSTREAMING(BOOL p0)`
#[doc(alias = "SET_ENABLE_VEHICLE_SLIPSTREAMING")]
#[doc(alias = "SetEnableVehicleSlipstreaming")]
#[inline]
pub fn set_enable_vehicle_slipstreaming(p0: bool) {
    invoke(0x20D901CF8C0E1B09, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_FORCE_HD_VEHICLE` — Native ID `0xEDCA3A43F7A24C2B` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetForceHdVehicle`
/// - C++ signature: `void SET_FORCE_HD_VEHICLE(Entity p0, BOOL p1)`
#[doc(alias = "SET_FORCE_HD_VEHICLE")]
#[doc(alias = "SetForceHdVehicle")]
#[inline]
pub fn set_force_hd_vehicle(p0: Entity, p1: bool) {
    invoke(0xEDCA3A43F7A24C2B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_FORCE_VEHICLE_ENGINE_DAMAGE_BY_BULLET` — Native ID `0xE1E235938071D4EC` (`corroborated`).
///
/// - FiveM Lua alias: `SetForceVehicleEngineDamageByBullet`
/// - C++ signature: `void SET_FORCE_VEHICLE_ENGINE_DAMAGE_BY_BULLET(Entity p0, BOOL p1)`
#[doc(alias = "SET_FORCE_VEHICLE_ENGINE_DAMAGE_BY_BULLET")]
#[doc(alias = "SetForceVehicleEngineDamageByBullet")]
#[inline]
pub fn set_force_vehicle_engine_damage_by_bullet(p0: Entity, p1: bool) {
    invoke(0xE1E235938071D4EC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_MISSION_TRAIN_AS_NO_LONGER_NEEDED` — Native ID `0xB64B641744189B7C` (`corroborated`).
///
/// - FiveM Lua alias: `SetMissionTrainAsNoLongerNeeded`
/// - C++ signature: `void SET_MISSION_TRAIN_AS_NO_LONGER_NEEDED(Any p0, BOOL p1)`
#[doc(alias = "SET_MISSION_TRAIN_AS_NO_LONGER_NEEDED")]
#[doc(alias = "SetMissionTrainAsNoLongerNeeded")]
#[inline]
pub fn set_mission_train_as_no_longer_needed(p0: Any, p1: bool) {
    invoke(0xB64B641744189B7C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_MISSION_TRAIN_COORDS` — Native ID `0xADCBB200795B4854` (`inferred-high`).
///
/// - FiveM Lua alias: `SetMissionTrainCoords`
/// - C++ signature: `void SET_MISSION_TRAIN_COORDS(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "SET_MISSION_TRAIN_COORDS")]
#[doc(alias = "SetMissionTrainCoords")]
#[inline]
pub fn set_mission_train_coords(p0: Entity, p1: Vector3, p2: f32) {
    invoke(0xADCBB200795B4854, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME` — Native ID `0xC729E2B501205689` (`corroborated`).
///
/// - FiveM Lua alias: `SetParkedVehicleDensityMultiplierThisFrame`
/// - C++ signature: `void SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME(float p0)`
#[doc(alias = "SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME")]
#[doc(alias = "SetParkedVehicleDensityMultiplierThisFrame")]
#[inline]
pub fn set_parked_vehicle_density_multiplier_this_frame(p0: f32) {
    invoke(0xC729E2B501205689, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_RANDOM_BOATS` — Native ID `0xB1C924780BB2BB92` (`corroborated`).
///
/// - FiveM Lua alias: `SetRandomBoats`
/// - C++ signature: `void SET_RANDOM_BOATS(BOOL p0)`
#[doc(alias = "SET_RANDOM_BOATS")]
#[doc(alias = "SetRandomBoats")]
#[inline]
pub fn set_random_boats(p0: bool) {
    invoke(0xB1C924780BB2BB92, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_RANDOM_TRAINS` — Native ID `0x817D5675EEA93911` (`corroborated`).
///
/// - FiveM Lua alias: `SetRandomTrains`
/// - C++ signature: `void SET_RANDOM_TRAINS(BOOL p0)`
#[doc(alias = "SET_RANDOM_TRAINS")]
#[doc(alias = "SetRandomTrains")]
#[inline]
pub fn set_random_trains(p0: bool) {
    invoke(0x817D5675EEA93911, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME` — Native ID `0x6F1E15F3E06E2BBB` (`corroborated`).
///
/// - FiveM Lua alias: `SetRandomVehicleDensityMultiplierThisFrame`
/// - C++ signature: `void SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME(float p0)`
#[doc(alias = "SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME")]
#[doc(alias = "SetRandomVehicleDensityMultiplierThisFrame")]
#[inline]
pub fn set_random_vehicle_density_multiplier_this_frame(p0: f32) {
    invoke(0x6F1E15F3E06E2BBB, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_SPECIAL_FLIGHT_MODE_RATIO` — Native ID `0x097595D7B800F25D` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetSpecialFlightModeRatio`
/// - C++ signature: `void SET_SPECIAL_FLIGHT_MODE_RATIO(Entity p0, float p1)`
#[doc(alias = "SET_SPECIAL_FLIGHT_MODE_RATIO")]
#[doc(alias = "SetSpecialFlightModeRatio")]
#[inline]
pub fn set_special_flight_mode_ratio(p0: Entity, p1: f32) {
    invoke(0x097595D7B800F25D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_TRAIN_CRUISE_SPEED` — Native ID `0x169486C3FEFDE14D` (`corroborated`).
///
/// - FiveM Lua alias: `SetTrainCruiseSpeed`
/// - C++ signature: `void SET_TRAIN_CRUISE_SPEED(Entity p0, float p1)`
#[doc(alias = "SET_TRAIN_CRUISE_SPEED")]
#[doc(alias = "SetTrainCruiseSpeed")]
#[inline]
pub fn set_train_cruise_speed(p0: Entity, p1: f32) {
    invoke(0x169486C3FEFDE14D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_TRAIN_SPEED` — Native ID `0x0833504420459440` (`corroborated`).
///
/// - FiveM Lua alias: `SetTrainSpeed`
/// - C++ signature: `void SET_TRAIN_SPEED(Entity p0, float p1)`
#[doc(alias = "SET_TRAIN_SPEED")]
#[doc(alias = "SetTrainSpeed")]
#[inline]
pub fn set_train_speed(p0: Entity, p1: f32) {
    invoke(0x0833504420459440, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_TRAIN_STOPS_FOR_STATIONS` — Native ID `0x55E0FF6EBE7D3FC8` (`corroborated`).
///
/// - FiveM Lua alias: `SetTrainStopsForStations`
/// - C++ signature: `void SET_TRAIN_STOPS_FOR_STATIONS(Entity p0, BOOL p1)`
#[doc(alias = "SET_TRAIN_STOPS_FOR_STATIONS")]
#[doc(alias = "SetTrainStopsForStations")]
#[inline]
pub fn set_train_stops_for_stations(p0: Entity, p1: bool) {
    invoke(0x55E0FF6EBE7D3FC8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_TRANSFORM_RATE_FOR_ANIMATION` — Native ID `0x99464807E038E5FF` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetTransformRateForAnimation`
/// - C++ signature: `void SET_TRANSFORM_RATE_FOR_ANIMATION(Entity p0, float p1)`
#[doc(alias = "SET_TRANSFORM_RATE_FOR_ANIMATION")]
#[doc(alias = "SetTransformRateForAnimation")]
#[inline]
pub fn set_transform_rate_for_animation(p0: Entity, p1: f32) {
    invoke(0x99464807E038E5FF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ACTIVE_DURING_PLAYBACK` — Native ID `0xCEE10C4718B0D4AD` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleActiveDuringPlayback`
/// - C++ signature: `void SET_VEHICLE_ACTIVE_DURING_PLAYBACK(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_ACTIVE_DURING_PLAYBACK")]
#[doc(alias = "SetVehicleActiveDuringPlayback")]
#[inline]
pub fn set_vehicle_active_during_playback(p0: Entity, p1: bool) {
    invoke(0xCEE10C4718B0D4AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ACTIVE_FOR_PED_NAVIGATION` — Native ID `0x10F7701F2CDFDC59` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleActiveForPedNavigation`
/// - C++ signature: `void SET_VEHICLE_ACTIVE_FOR_PED_NAVIGATION(Entity p0, int p1)`
#[doc(alias = "SET_VEHICLE_ACTIVE_FOR_PED_NAVIGATION")]
#[doc(alias = "SetVehicleActiveForPedNavigation")]
#[inline]
pub fn set_vehicle_active_for_ped_navigation(p0: Entity, p1: i32) {
    invoke(0x10F7701F2CDFDC59, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ACT_AS_IF_HAS_SIREN_ON` — Native ID `0x313396396BBC68B5` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleActAsIfHasSirenOn`
/// - C++ signature: `void SET_VEHICLE_ACT_AS_IF_HAS_SIREN_ON(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_ACT_AS_IF_HAS_SIREN_ON")]
#[doc(alias = "SetVehicleActAsIfHasSirenOn")]
#[inline]
pub fn set_vehicle_act_as_if_has_siren_on(p0: Entity, p1: bool) {
    invoke(0x313396396BBC68B5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ACT_AS_IF_HIGH_SPEED_FOR_FRAG_SMASHING` — Native ID `0x17DF6BE4854EEE0A` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleActAsIfHighSpeedForFragSmashing`
/// - C++ signature: `void SET_VEHICLE_ACT_AS_IF_HIGH_SPEED_FOR_FRAG_SMASHING(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_ACT_AS_IF_HIGH_SPEED_FOR_FRAG_SMASHING")]
#[doc(alias = "SetVehicleActAsIfHighSpeedForFragSmashing")]
#[inline]
pub fn set_vehicle_act_as_if_high_speed_for_frag_smashing(p0: Entity, p1: bool) {
    invoke(0x17DF6BE4854EEE0A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_AI_CAN_USE_EXCLUSIVE_SEATS` — Native ID `0x0598EEF1F76C2504` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleAiCanUseExclusiveSeats`
/// - C++ signature: `void SET_VEHICLE_AI_CAN_USE_EXCLUSIVE_SEATS(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_AI_CAN_USE_EXCLUSIVE_SEATS")]
#[doc(alias = "SetVehicleAiCanUseExclusiveSeats")]
#[inline]
pub fn set_vehicle_ai_can_use_exclusive_seats(p0: Entity, p1: bool) {
    invoke(0x0598EEF1F76C2504, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ALARM` — Native ID `0xAF1B44ADE11A2AB3` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleAlarm`
/// - C++ signature: `void SET_VEHICLE_ALARM(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_ALARM")]
#[doc(alias = "SetVehicleAlarm")]
#[inline]
pub fn set_vehicle_alarm(p0: Entity, p1: bool) {
    invoke(0xAF1B44ADE11A2AB3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ALLOW_HOMING_MISSLE_LOCKON` — Native ID `0x957CF746EDBF17A6` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleAllowHomingMissleLockon`
/// - C++ signature: `void SET_VEHICLE_ALLOW_HOMING_MISSLE_LOCKON(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_ALLOW_HOMING_MISSLE_LOCKON")]
#[doc(alias = "SetVehicleAllowHomingMissleLockon")]
#[inline]
pub fn set_vehicle_allow_homing_missle_lockon(p0: Entity, p1: bool) {
    invoke(0x957CF746EDBF17A6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ALLOW_HOMING_MISSLE_LOCKON_SYNCED` — Native ID `0x330984446DA4D737` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleAllowHomingMissleLockonSynced`
/// - C++ signature: `void SET_VEHICLE_ALLOW_HOMING_MISSLE_LOCKON_SYNCED(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_ALLOW_HOMING_MISSLE_LOCKON_SYNCED")]
#[doc(alias = "SetVehicleAllowHomingMissleLockonSynced")]
#[inline]
pub fn set_vehicle_allow_homing_missle_lockon_synced(p0: Entity, p1: bool) {
    invoke(0x330984446DA4D737, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_AUTOMATICALLY_ATTACHES` — Native ID `0xE326BD21AFECAB6A` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleAutomaticallyAttaches`
/// - C++ signature: `void SET_VEHICLE_AUTOMATICALLY_ATTACHES(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_VEHICLE_AUTOMATICALLY_ATTACHES")]
#[doc(alias = "SetVehicleAutomaticallyAttaches")]
#[inline]
pub fn set_vehicle_automatically_attaches(p0: Entity, p1: bool, p2: bool) {
    invoke(0xE326BD21AFECAB6A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_VEHICLE_BODY_HEALTH` — Native ID `0x0D73985FAA33551B` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleBodyHealth`
/// - C++ signature: `void SET_VEHICLE_BODY_HEALTH(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_BODY_HEALTH")]
#[doc(alias = "SetVehicleBodyHealth")]
#[inline]
pub fn set_vehicle_body_health(p0: Entity, p1: f32) {
    invoke(0x0D73985FAA33551B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_BURNOUT` — Native ID `0x59D3075D3CDA5945` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleBurnout`
/// - C++ signature: `void SET_VEHICLE_BURNOUT(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_BURNOUT")]
#[doc(alias = "SetVehicleBurnout")]
#[inline]
pub fn set_vehicle_burnout(p0: Entity, p1: bool) {
    invoke(0x59D3075D3CDA5945, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_CAN_BE_TARGETTED` — Native ID `0x4BB523E9FADAB45F` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleCanBeTargetted`
/// - C++ signature: `void SET_VEHICLE_CAN_BE_TARGETTED(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_CAN_BE_TARGETTED")]
#[doc(alias = "SetVehicleCanBeTargetted")]
#[inline]
pub fn set_vehicle_can_be_targetted(p0: Entity, p1: bool) {
    invoke(0x4BB523E9FADAB45F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_CAN_BE_USED_BY_FLEEING_PEDS` — Native ID `0x1BB2A2C634077DA9` (`inferred-high`).
///
/// - FiveM Lua alias: `SetVehicleCanBeUsedByFleeingPeds`
/// - C++ signature: `void SET_VEHICLE_CAN_BE_USED_BY_FLEEING_PEDS(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_CAN_BE_USED_BY_FLEEING_PEDS")]
#[doc(alias = "SetVehicleCanBeUsedByFleeingPeds")]
#[inline]
pub fn set_vehicle_can_be_used_by_fleeing_peds(p0: Entity, p1: bool) {
    invoke(0x1BB2A2C634077DA9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED` — Native ID `0x17EEABE3B407ECE5` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleCanBeVisiblyDamaged`
/// - C++ signature: `void SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED")]
#[doc(alias = "SetVehicleCanBeVisiblyDamaged")]
#[inline]
pub fn set_vehicle_can_be_visibly_damaged(p0: Entity, p1: bool) {
    invoke(0x17EEABE3B407ECE5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_CAN_BREAK` — Native ID `0x4B9B99EE3A1262A6` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleCanBreak`
/// - C++ signature: `void SET_VEHICLE_CAN_BREAK(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_CAN_BREAK")]
#[doc(alias = "SetVehicleCanBreak")]
#[inline]
pub fn set_vehicle_can_break(p0: Entity, p1: bool) {
    invoke(0x4B9B99EE3A1262A6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_CHEAT_POWER_INCREASE` — Native ID `0xAD41E5E73182066B` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleCheatPowerIncrease`
/// - C++ signature: `void SET_VEHICLE_CHEAT_POWER_INCREASE(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_CHEAT_POWER_INCREASE")]
#[doc(alias = "SetVehicleCheatPowerIncrease")]
#[inline]
pub fn set_vehicle_cheat_power_increase(p0: Entity, p1: f32) {
    invoke(0xAD41E5E73182066B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME` — Native ID `0x03D84ECC9F9C8B14` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDensityMultiplierThisFrame`
/// - C++ signature: `void SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME(float p0)`
#[doc(alias = "SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME")]
#[doc(alias = "SetVehicleDensityMultiplierThisFrame")]
#[inline]
pub fn set_vehicle_density_multiplier_this_frame(p0: f32) {
    invoke(0x03D84ECC9F9C8B14, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_VEHICLE_DIRT_LEVEL` — Native ID `0x116EA2F58A73CB9F` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDirtLevel`
/// - C++ signature: `void SET_VEHICLE_DIRT_LEVEL(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_DIRT_LEVEL")]
#[doc(alias = "SetVehicleDirtLevel")]
#[inline]
pub fn set_vehicle_dirt_level(p0: Entity, p1: f32) {
    invoke(0x116EA2F58A73CB9F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_DOORS_LOCKED` — Native ID `0xF8A2AA2669087595` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorsLocked`
/// - C++ signature: `void SET_VEHICLE_DOORS_LOCKED(Entity p0, int p1)`
#[doc(alias = "SET_VEHICLE_DOORS_LOCKED")]
#[doc(alias = "SetVehicleDoorsLocked")]
#[inline]
pub fn set_vehicle_doors_locked(p0: Entity, p1: i32) {
    invoke(0xF8A2AA2669087595, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_DOORS_LOCKED_FOR_ALL_PLAYERS` — Native ID `0x56B70723DC7E6882` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorsLockedForAllPlayers`
/// - C++ signature: `void SET_VEHICLE_DOORS_LOCKED_FOR_ALL_PLAYERS(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_DOORS_LOCKED_FOR_ALL_PLAYERS")]
#[doc(alias = "SetVehicleDoorsLockedForAllPlayers")]
#[inline]
pub fn set_vehicle_doors_locked_for_all_players(p0: Entity, p1: bool) {
    invoke(0x56B70723DC7E6882, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_DOORS_LOCKED_FOR_PLAYER` — Native ID `0x047290F0CA65715E` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorsLockedForPlayer`
/// - C++ signature: `void SET_VEHICLE_DOORS_LOCKED_FOR_PLAYER(Any p0, Any p1, Any p2, BOOL p3)`
#[doc(alias = "SET_VEHICLE_DOORS_LOCKED_FOR_PLAYER")]
#[doc(alias = "SetVehicleDoorsLockedForPlayer")]
#[inline]
pub fn set_vehicle_doors_locked_for_player(p0: Any, p1: Any, p2: Any, p3: bool) {
    invoke(0x047290F0CA65715E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::SET_VEHICLE_DOORS_SHUT` — Native ID `0xA4EE0DA55B00329B` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorsShut`
/// - C++ signature: `void SET_VEHICLE_DOORS_SHUT(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_DOORS_SHUT")]
#[doc(alias = "SetVehicleDoorsShut")]
#[inline]
pub fn set_vehicle_doors_shut(p0: Entity, p1: bool) {
    invoke(0xA4EE0DA55B00329B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_DOOR_BROKEN` — Native ID `0x5E39287F699930DF` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorBroken`
/// - C++ signature: `void SET_VEHICLE_DOOR_BROKEN(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_VEHICLE_DOOR_BROKEN")]
#[doc(alias = "SetVehicleDoorBroken")]
#[inline]
pub fn set_vehicle_door_broken(p0: Entity, p1: i32, p2: bool) {
    invoke(0x5E39287F699930DF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_VEHICLE_DOOR_CONTROL` — Native ID `0x457EB1302A80EF14` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorControl`
/// - C++ signature: `void SET_VEHICLE_DOOR_CONTROL(Entity p0, int p1, int p2, float p3)`
#[doc(alias = "SET_VEHICLE_DOOR_CONTROL")]
#[doc(alias = "SetVehicleDoorControl")]
#[inline]
pub fn set_vehicle_door_control(p0: Entity, p1: i32, p2: i32, p3: f32) {
    invoke(0x457EB1302A80EF14, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::SET_VEHICLE_DOOR_LATCHED` — Native ID `0x14CED5C3F9075DFD` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorLatched`
/// - C++ signature: `void SET_VEHICLE_DOOR_LATCHED(Entity p0, int p1, BOOL p2, BOOL p3, BOOL p4)`
#[doc(alias = "SET_VEHICLE_DOOR_LATCHED")]
#[doc(alias = "SetVehicleDoorLatched")]
#[inline]
pub fn set_vehicle_door_latched(p0: Entity, p1: i32, p2: bool, p3: bool, p4: bool) {
    invoke(0x14CED5C3F9075DFD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::SET_VEHICLE_DOOR_OPEN` — Native ID `0x5B98DBEDAAF31C6D` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorOpen`
/// - C++ signature: `void SET_VEHICLE_DOOR_OPEN(Entity p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "SET_VEHICLE_DOOR_OPEN")]
#[doc(alias = "SetVehicleDoorOpen")]
#[inline]
pub fn set_vehicle_door_open(p0: Entity, p1: i32, p2: bool, p3: bool) {
    invoke(0x5B98DBEDAAF31C6D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::SET_VEHICLE_DOOR_SHUT` — Native ID `0xE02F15F695C3DB46` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleDoorShut`
/// - C++ signature: `void SET_VEHICLE_DOOR_SHUT(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_VEHICLE_DOOR_SHUT")]
#[doc(alias = "SetVehicleDoorShut")]
#[inline]
pub fn set_vehicle_door_shut(p0: Entity, p1: i32, p2: bool) {
    invoke(0xE02F15F695C3DB46, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_VEHICLE_ENGINE_CAN_DEGRADE` — Native ID `0x58E3D977B71B3EC8` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleEngineCanDegrade`
/// - C++ signature: `void SET_VEHICLE_ENGINE_CAN_DEGRADE(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_ENGINE_CAN_DEGRADE")]
#[doc(alias = "SetVehicleEngineCanDegrade")]
#[inline]
pub fn set_vehicle_engine_can_degrade(p0: Entity, p1: bool) {
    invoke(0x58E3D977B71B3EC8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ENGINE_HEALTH` — Native ID `0x74B9AB107423A466` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleEngineHealth`
/// - C++ signature: `void SET_VEHICLE_ENGINE_HEALTH(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_ENGINE_HEALTH")]
#[doc(alias = "SetVehicleEngineHealth")]
#[inline]
pub fn set_vehicle_engine_health(p0: Entity, p1: f32) {
    invoke(0x74B9AB107423A466, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ENGINE_ON` — Native ID `0x3465D18749B305EB` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleEngineOn`
/// - C++ signature: `void SET_VEHICLE_ENGINE_ON(Entity p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "SET_VEHICLE_ENGINE_ON")]
#[doc(alias = "SetVehicleEngineOn")]
#[inline]
pub fn set_vehicle_engine_on(p0: Entity, p1: bool, p2: bool, p3: bool) {
    invoke(0x3465D18749B305EB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::SET_VEHICLE_EXCLUSIVE_DRIVER` — Native ID `0xC46B9C49394640ED` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleExclusiveDriver`
/// - C++ signature: `void SET_VEHICLE_EXCLUSIVE_DRIVER(Entity p0, Entity p1, int p2)`
#[doc(alias = "SET_VEHICLE_EXCLUSIVE_DRIVER")]
#[doc(alias = "SetVehicleExclusiveDriver")]
#[inline]
pub fn set_vehicle_exclusive_driver(p0: Entity, p1: Entity, p2: i32) {
    invoke(0xC46B9C49394640ED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_VEHICLE_EXPLODES_ON_HIGH_EXPLOSION_DAMAGE` — Native ID `0x989E1E5C5BFD6C63` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleExplodesOnHighExplosionDamage`
/// - C++ signature: `void SET_VEHICLE_EXPLODES_ON_HIGH_EXPLOSION_DAMAGE(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_EXPLODES_ON_HIGH_EXPLOSION_DAMAGE")]
#[doc(alias = "SetVehicleExplodesOnHighExplosionDamage")]
#[inline]
pub fn set_vehicle_explodes_on_high_explosion_damage(p0: Entity, p1: bool) {
    invoke(0x989E1E5C5BFD6C63, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_FIXED` — Native ID `0x562E51A9867EED7D` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleFixed`
/// - C++ signature: `void SET_VEHICLE_FIXED(Entity p0)`
#[doc(alias = "SET_VEHICLE_FIXED")]
#[doc(alias = "SetVehicleFixed")]
#[inline]
pub fn set_vehicle_fixed(p0: Entity) {
    invoke(0x562E51A9867EED7D, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SET_VEHICLE_FORWARD_SPEED` — Native ID `0x60ED09180606D50B` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleForwardSpeed`
/// - C++ signature: `void SET_VEHICLE_FORWARD_SPEED(Entity p0, float p1, BOOL p2)`
#[doc(alias = "SET_VEHICLE_FORWARD_SPEED")]
#[doc(alias = "SetVehicleForwardSpeed")]
#[inline]
pub fn set_vehicle_forward_speed(p0: Entity, p1: f32, p2: bool) {
    invoke(0x60ED09180606D50B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_VEHICLE_FRICTION_OVERRIDE` — Native ID `0x080B82B65DBB2DCF` (`inferred-high`).
///
/// - FiveM Lua alias: `SetVehicleFrictionOverride`
/// - C++ signature: `void SET_VEHICLE_FRICTION_OVERRIDE(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_FRICTION_OVERRIDE")]
#[doc(alias = "SetVehicleFrictionOverride")]
#[inline]
pub fn set_vehicle_friction_override(p0: Entity, p1: f32) {
    invoke(0x080B82B65DBB2DCF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_FULLBEAM` — Native ID `0x9408EC238C9C66B2` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleFullbeam`
/// - C++ signature: `void SET_VEHICLE_FULLBEAM(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_FULLBEAM")]
#[doc(alias = "SetVehicleFullbeam")]
#[inline]
pub fn set_vehicle_fullbeam(p0: Entity, p1: bool) {
    invoke(0x9408EC238C9C66B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_GRAVITY` — Native ID `0x588ADBCC60B33179` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleGravity`
/// - C++ signature: `void SET_VEHICLE_GRAVITY(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_GRAVITY")]
#[doc(alias = "SetVehicleGravity")]
#[inline]
pub fn set_vehicle_gravity(p0: Entity, p1: bool) {
    invoke(0x588ADBCC60B33179, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_HANDBRAKE` — Native ID `0x3B1668EF6E41AE51` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleHandbrake`
/// - C++ signature: `void SET_VEHICLE_HANDBRAKE(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_HANDBRAKE")]
#[doc(alias = "SetVehicleHandbrake")]
#[inline]
pub fn set_vehicle_handbrake(p0: Entity, p1: bool) {
    invoke(0x3B1668EF6E41AE51, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER` — Native ID `0x12C6863A44A5C057` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleHasBeenOwnedByPlayer`
/// - C++ signature: `void SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER")]
#[doc(alias = "SetVehicleHasBeenOwnedByPlayer")]
#[inline]
pub fn set_vehicle_has_been_owned_by_player(p0: Entity, p1: bool) {
    invoke(0x12C6863A44A5C057, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_HAS_MUTED_SIRENS` — Native ID `0xA8F21F3C1960BF50` (`inferred-high`).
///
/// - FiveM Lua alias: `SetVehicleHasMutedSirens`
/// - C++ signature: `void SET_VEHICLE_HAS_MUTED_SIRENS(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_HAS_MUTED_SIRENS")]
#[doc(alias = "SetVehicleHasMutedSirens")]
#[inline]
pub fn set_vehicle_has_muted_sirens(p0: Entity, p1: bool) {
    invoke(0xA8F21F3C1960BF50, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_HAS_STRONG_AXLES` — Native ID `0x5BA55E03DADDAC37` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleHasStrongAxles`
/// - C++ signature: `void SET_VEHICLE_HAS_STRONG_AXLES(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_HAS_STRONG_AXLES")]
#[doc(alias = "SetVehicleHasStrongAxles")]
#[inline]
pub fn set_vehicle_has_strong_axles(p0: Entity, p1: bool) {
    invoke(0x5BA55E03DADDAC37, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_HAS_UNBREAKABLE_LIGHTS` — Native ID `0xFD75FA0D36FC7AA1` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleHasUnbreakableLights`
/// - C++ signature: `void SET_VEHICLE_HAS_UNBREAKABLE_LIGHTS(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_HAS_UNBREAKABLE_LIGHTS")]
#[doc(alias = "SetVehicleHasUnbreakableLights")]
#[inline]
pub fn set_vehicle_has_unbreakable_lights(p0: Entity, p1: bool) {
    invoke(0xFD75FA0D36FC7AA1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_INDICATOR_LIGHTS` — Native ID `0x1561A233A564614A` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleIndicatorLights`
/// - C++ signature: `void SET_VEHICLE_INDICATOR_LIGHTS(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_VEHICLE_INDICATOR_LIGHTS")]
#[doc(alias = "SetVehicleIndicatorLights")]
#[inline]
pub fn set_vehicle_indicator_lights(p0: Entity, p1: bool, p2: bool) {
    invoke(0x1561A233A564614A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_VEHICLE_INDIVIDUAL_DOORS_LOCKED` — Native ID `0x6A33BF09560E28AE` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleIndividualDoorsLocked`
/// - C++ signature: `void SET_VEHICLE_INDIVIDUAL_DOORS_LOCKED(Entity p0, int p1, int p2)`
#[doc(alias = "SET_VEHICLE_INDIVIDUAL_DOORS_LOCKED")]
#[doc(alias = "SetVehicleIndividualDoorsLocked")]
#[inline]
pub fn set_vehicle_individual_doors_locked(p0: Entity, p1: i32, p2: i32) {
    invoke(0x6A33BF09560E28AE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_VEHICLE_INFLUENCES_WANTED_LEVEL` — Native ID `0x02AFE25D3E7BD0BF` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleInfluencesWantedLevel`
/// - C++ signature: `void SET_VEHICLE_INFLUENCES_WANTED_LEVEL(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_INFLUENCES_WANTED_LEVEL")]
#[doc(alias = "SetVehicleInfluencesWantedLevel")]
#[inline]
pub fn set_vehicle_influences_wanted_level(p0: Entity, p1: bool) {
    invoke(0x02AFE25D3E7BD0BF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_INTERIORLIGHT` — Native ID `0x0A0EB658A09199B2` (`inferred-high`).
///
/// - FiveM Lua alias: `SetVehicleInteriorlight`
/// - C++ signature: `void SET_VEHICLE_INTERIORLIGHT(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_INTERIORLIGHT")]
#[doc(alias = "SetVehicleInteriorlight")]
#[inline]
pub fn set_vehicle_interiorlight(p0: Entity, p1: bool) {
    invoke(0x0A0EB658A09199B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_IS_CONSIDERED_BY_PLAYER` — Native ID `0x93A7DA1AAB7FF2C7` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleIsConsideredByPlayer`
/// - C++ signature: `void SET_VEHICLE_IS_CONSIDERED_BY_PLAYER(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_IS_CONSIDERED_BY_PLAYER")]
#[doc(alias = "SetVehicleIsConsideredByPlayer")]
#[inline]
pub fn set_vehicle_is_considered_by_player(p0: Entity, p1: bool) {
    invoke(0x93A7DA1AAB7FF2C7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_IS_RACING` — Native ID `0x8B9E8081D61EC556` (`inferred-high`).
///
/// - FiveM Lua alias: `SetVehicleIsRacing`
/// - C++ signature: `void SET_VEHICLE_IS_RACING(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_IS_RACING")]
#[doc(alias = "SetVehicleIsRacing")]
#[inline]
pub fn set_vehicle_is_racing(p0: Entity, p1: bool) {
    invoke(0x8B9E8081D61EC556, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_IS_STOLEN` — Native ID `0x200DA36593CD037E` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleIsStolen`
/// - C++ signature: `void SET_VEHICLE_IS_STOLEN(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_IS_STOLEN")]
#[doc(alias = "SetVehicleIsStolen")]
#[inline]
pub fn set_vehicle_is_stolen(p0: Entity, p1: bool) {
    invoke(0x200DA36593CD037E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_KEEP_ENGINE_ON_WHEN_ABANDONED` — Native ID `0x17C5DC7CEAB64580` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleKeepEngineOnWhenAbandoned`
/// - C++ signature: `void SET_VEHICLE_KEEP_ENGINE_ON_WHEN_ABANDONED(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_KEEP_ENGINE_ON_WHEN_ABANDONED")]
#[doc(alias = "SetVehicleKeepEngineOnWhenAbandoned")]
#[inline]
pub fn set_vehicle_keep_engine_on_when_abandoned(p0: Entity, p1: bool) {
    invoke(0x17C5DC7CEAB64580, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_LIGHTS` — Native ID `0x6AD351829D60F5F1` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleLights`
/// - C++ signature: `void SET_VEHICLE_LIGHTS(Entity p0, int p1)`
#[doc(alias = "SET_VEHICLE_LIGHTS")]
#[doc(alias = "SetVehicleLights")]
#[inline]
pub fn set_vehicle_lights(p0: Entity, p1: i32) {
    invoke(0x6AD351829D60F5F1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_LIGHT_MULTIPLIER` — Native ID `0xD5CB7CBD91099B78` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleLightMultiplier`
/// - C++ signature: `void SET_VEHICLE_LIGHT_MULTIPLIER(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_LIGHT_MULTIPLIER")]
#[doc(alias = "SetVehicleLightMultiplier")]
#[inline]
pub fn set_vehicle_light_multiplier(p0: Entity, p1: bool) {
    invoke(0xD5CB7CBD91099B78, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_LIMIT_SPEED_WHEN_PLAYER_INACTIVE` — Native ID `0x79114035708A6BE3` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleLimitSpeedWhenPlayerInactive`
/// - C++ signature: `void SET_VEHICLE_LIMIT_SPEED_WHEN_PLAYER_INACTIVE(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_LIMIT_SPEED_WHEN_PLAYER_INACTIVE")]
#[doc(alias = "SetVehicleLimitSpeedWhenPlayerInactive")]
#[inline]
pub fn set_vehicle_limit_speed_when_player_inactive(p0: Entity, p1: bool) {
    invoke(0x79114035708A6BE3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_LOD_MULTIPLIER` — Native ID `0x615133F0A0A1D4E4` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleLodMultiplier`
/// - C++ signature: `void SET_VEHICLE_LOD_MULTIPLIER(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_LOD_MULTIPLIER")]
#[doc(alias = "SetVehicleLodMultiplier")]
#[inline]
pub fn set_vehicle_lod_multiplier(p0: Entity, p1: f32) {
    invoke(0x615133F0A0A1D4E4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_MAX_SPEED` — Native ID `0xD264EE6C33562751` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleMaxSpeed`
/// - C++ signature: `void SET_VEHICLE_MAX_SPEED(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_MAX_SPEED")]
#[doc(alias = "SetVehicleMaxSpeed")]
#[inline]
pub fn set_vehicle_max_speed(p0: Entity, p1: f32) {
    invoke(0xD264EE6C33562751, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_MODEL_IS_SUPPRESSED` — Native ID `0x7991D342A806DA20` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleModelIsSuppressed`
/// - C++ signature: `void SET_VEHICLE_MODEL_IS_SUPPRESSED(Hash p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_MODEL_IS_SUPPRESSED")]
#[doc(alias = "SetVehicleModelIsSuppressed")]
#[inline]
pub fn set_vehicle_model_is_suppressed(p0: Hash, p1: bool) {
    invoke(0x7991D342A806DA20, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_MOD_KIT` — Native ID `0x3A33F4F946FA55EE` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleModKit`
/// - C++ signature: `void SET_VEHICLE_MOD_KIT(Entity p0, int p1)`
#[doc(alias = "SET_VEHICLE_MOD_KIT")]
#[doc(alias = "SetVehicleModKit")]
#[inline]
pub fn set_vehicle_mod_kit(p0: Entity, p1: i32) {
    invoke(0x3A33F4F946FA55EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_NOT_STEALABLE_AMBIENTLY` — Native ID `0xA654094DF6368F51` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleNotStealableAmbiently`
/// - C++ signature: `void SET_VEHICLE_NOT_STEALABLE_AMBIENTLY(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_NOT_STEALABLE_AMBIENTLY")]
#[doc(alias = "SetVehicleNotStealableAmbiently")]
#[inline]
pub fn set_vehicle_not_stealable_ambiently(p0: Entity, p1: bool) {
    invoke(0xA654094DF6368F51, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_ON_GROUND_PROPERLY` — Native ID `0xFE1F80AD8D9CCCDA` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleOnGroundProperly`
/// - C++ signature: `BOOL SET_VEHICLE_ON_GROUND_PROPERLY(Entity p0, BOOL p1, int p2, BOOL p3)`
#[doc(alias = "SET_VEHICLE_ON_GROUND_PROPERLY")]
#[doc(alias = "SetVehicleOnGroundProperly")]
#[inline]
pub fn set_vehicle_on_ground_properly(p0: Entity, p1: bool, p2: i32, p3: bool) -> bool {
    invoke(0xFE1F80AD8D9CCCDA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::SET_VEHICLE_OUT_OF_CONTROL` — Native ID `0x6F3C6EA75E7D4D13` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleOutOfControl`
/// - C++ signature: `void SET_VEHICLE_OUT_OF_CONTROL(Entity p0, BOOL p1, BOOL p2, Entity p3)`
#[doc(alias = "SET_VEHICLE_OUT_OF_CONTROL")]
#[doc(alias = "SetVehicleOutOfControl")]
#[inline]
pub fn set_vehicle_out_of_control(p0: Entity, p1: bool, p2: bool, p3: Entity) {
    invoke(0x6F3C6EA75E7D4D13, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::SET_VEHICLE_PETROL_TANK_HEALTH` — Native ID `0x1C4136B3954D6E71` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehiclePetrolTankHealth`
/// - C++ signature: `void SET_VEHICLE_PETROL_TANK_HEALTH(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_PETROL_TANK_HEALTH")]
#[doc(alias = "SetVehiclePetrolTankHealth")]
#[inline]
pub fn set_vehicle_petrol_tank_health(p0: Entity, p1: f32) {
    invoke(0x1C4136B3954D6E71, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_PROVIDES_COVER` — Native ID `0x70E8DE0B9AD8EDB8` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleProvidesCover`
/// - C++ signature: `void SET_VEHICLE_PROVIDES_COVER(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_VEHICLE_PROVIDES_COVER")]
#[doc(alias = "SetVehicleProvidesCover")]
#[inline]
pub fn set_vehicle_provides_cover(p0: Entity, p1: bool, p2: bool) {
    invoke(0x70E8DE0B9AD8EDB8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::SET_VEHICLE_SHOOT_AT_TARGET` — Native ID `0x99A4C19248641873` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleShootAtTarget`
/// - C++ signature: `void SET_VEHICLE_SHOOT_AT_TARGET(Entity p0, Entity p1, Entity p2, BOOL p3, BOOL p4)`
#[doc(alias = "SET_VEHICLE_SHOOT_AT_TARGET")]
#[doc(alias = "SetVehicleShootAtTarget")]
#[inline]
pub fn set_vehicle_shoot_at_target(p0: Entity, p1: Entity, p2: Entity, p3: bool, p4: bool) {
    invoke(0x99A4C19248641873, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::SET_VEHICLE_STAYS_FROZEN_WHEN_CLEANED_UP` — Native ID `0x1F7F88DEDC5C5479` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleStaysFrozenWhenCleanedUp`
/// - C++ signature: `void SET_VEHICLE_STAYS_FROZEN_WHEN_CLEANED_UP(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_STAYS_FROZEN_WHEN_CLEANED_UP")]
#[doc(alias = "SetVehicleStaysFrozenWhenCleanedUp")]
#[inline]
pub fn set_vehicle_stays_frozen_when_cleaned_up(p0: Entity, p1: bool) {
    invoke(0x1F7F88DEDC5C5479, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_STEER_BIAS` — Native ID `0x1611B03C7B2551EE` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleSteerBias`
/// - C++ signature: `void SET_VEHICLE_STEER_BIAS(Entity p0, float p1)`
#[doc(alias = "SET_VEHICLE_STEER_BIAS")]
#[doc(alias = "SetVehicleSteerBias")]
#[inline]
pub fn set_vehicle_steer_bias(p0: Entity, p1: f32) {
    invoke(0x1611B03C7B2551EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_STOP_INSTANTLY_WHEN_PLAYER_INACTIVE` — Native ID `0xB7AF8A9837B1EC7B` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleStopInstantlyWhenPlayerInactive`
/// - C++ signature: `void SET_VEHICLE_STOP_INSTANTLY_WHEN_PLAYER_INACTIVE(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_STOP_INSTANTLY_WHEN_PLAYER_INACTIVE")]
#[doc(alias = "SetVehicleStopInstantlyWhenPlayerInactive")]
#[inline]
pub fn set_vehicle_stop_instantly_when_player_inactive(p0: Entity, p1: bool) {
    invoke(0xB7AF8A9837B1EC7B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_STRONG` — Native ID `0x36077FC254CEAAEA` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleStrong`
/// - C++ signature: `void SET_VEHICLE_STRONG(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_STRONG")]
#[doc(alias = "SetVehicleStrong")]
#[inline]
pub fn set_vehicle_strong(p0: Entity, p1: bool) {
    invoke(0x36077FC254CEAAEA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_TYRES_CAN_BURST` — Native ID `0xCAEF901A142F5B16` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleTyresCanBurst`
/// - C++ signature: `void SET_VEHICLE_TYRES_CAN_BURST(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_TYRES_CAN_BURST")]
#[doc(alias = "SetVehicleTyresCanBurst")]
#[inline]
pub fn set_vehicle_tyres_can_burst(p0: Entity, p1: bool) {
    invoke(0xCAEF901A142F5B16, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_TYRE_BURST` — Native ID `0x7EBEF0D1E7E88C8D` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleTyreBurst`
/// - C++ signature: `void SET_VEHICLE_TYRE_BURST(Entity p0, int p1, BOOL p2, float p3)`
#[doc(alias = "SET_VEHICLE_TYRE_BURST")]
#[doc(alias = "SetVehicleTyreBurst")]
#[inline]
pub fn set_vehicle_tyre_burst(p0: Entity, p1: i32, p2: bool, p3: f32) {
    invoke(0x7EBEF0D1E7E88C8D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::SET_VEHICLE_TYRE_FIXED` — Native ID `0xE96DF8FD94B93678` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehicleTyreFixed`
/// - C++ signature: `void SET_VEHICLE_TYRE_FIXED(Entity p0, int p1)`
#[doc(alias = "SET_VEHICLE_TYRE_FIXED")]
#[doc(alias = "SetVehicleTyreFixed")]
#[inline]
pub fn set_vehicle_tyre_fixed(p0: Entity, p1: i32) {
    invoke(0xE96DF8FD94B93678, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_UNDRIVEABLE` — Native ID `0x8EC5D56B9177B454` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleUndriveable`
/// - C++ signature: `void SET_VEHICLE_UNDRIVEABLE(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_UNDRIVEABLE")]
#[doc(alias = "SetVehicleUndriveable")]
#[inline]
pub fn set_vehicle_undriveable(p0: Entity, p1: bool) {
    invoke(0x8EC5D56B9177B454, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_WHEELS_CAN_BREAK` — Native ID `0xFD8A04887C6EC83B` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleWheelsCanBreak`
/// - C++ signature: `void SET_VEHICLE_WHEELS_CAN_BREAK(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_WHEELS_CAN_BREAK")]
#[doc(alias = "SetVehicleWheelsCanBreak")]
#[inline]
pub fn set_vehicle_wheels_can_break(p0: Entity, p1: bool) {
    invoke(0xFD8A04887C6EC83B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_VEHICLE_WHEELS_CAN_BREAK_OFF_WHEN_BLOW_UP` — Native ID `0x8654434E3B9D386C` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleWheelsCanBreakOffWhenBlowUp`
/// - C++ signature: `void SET_VEHICLE_WHEELS_CAN_BREAK_OFF_WHEN_BLOW_UP(Entity p0, BOOL p1)`
#[doc(alias = "SET_VEHICLE_WHEELS_CAN_BREAK_OFF_WHEN_BLOW_UP")]
#[doc(alias = "SetVehicleWheelsCanBreakOffWhenBlowUp")]
#[inline]
pub fn set_vehicle_wheels_can_break_off_when_blow_up(p0: Entity, p1: bool) {
    invoke(0x8654434E3B9D386C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SET_WHEELIE_ENABLED` — Native ID `0x8FB505306D7A104C` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetWheelieEnabled`
/// - C++ signature: `void SET_WHEELIE_ENABLED(Entity p0, BOOL p1)`
#[doc(alias = "SET_WHEELIE_ENABLED")]
#[doc(alias = "SetWheelieEnabled")]
#[inline]
pub fn set_wheelie_enabled(p0: Entity, p1: bool) {
    invoke(0x8FB505306D7A104C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::SKIP_TIME_IN_PLAYBACK_RECORDED_VEHICLE` — Native ID `0xAB0EAE71BC5183FC` (`inferred-medium`).
///
/// - FiveM Lua alias: `SkipTimeInPlaybackRecordedVehicle`
/// - C++ signature: `void SKIP_TIME_IN_PLAYBACK_RECORDED_VEHICLE(Entity p0, float p1)`
#[doc(alias = "SKIP_TIME_IN_PLAYBACK_RECORDED_VEHICLE")]
#[doc(alias = "SkipTimeInPlaybackRecordedVehicle")]
#[inline]
pub fn skip_time_in_playback_recorded_vehicle(p0: Entity, p1: f32) {
    invoke(0xAB0EAE71BC5183FC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::STOP_BRINGING_VEHICLE_TO_HALT` — Native ID `0x0225E7D183F9CCF4` (`corroborated`).
///
/// - FiveM Lua alias: `StopBringingVehicleToHalt`
/// - C++ signature: `void STOP_BRINGING_VEHICLE_TO_HALT(Entity p0)`
#[doc(alias = "STOP_BRINGING_VEHICLE_TO_HALT")]
#[doc(alias = "StopBringingVehicleToHalt")]
#[inline]
pub fn stop_bringing_vehicle_to_halt(p0: Entity) {
    invoke(0x0225E7D183F9CCF4, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::STOP_PLAYBACK_RECORDED_VEHICLE` — Native ID `0x528B413D75A2E3E8` (`inferred-medium`).
///
/// - FiveM Lua alias: `StopPlaybackRecordedVehicle`
/// - C++ signature: `void STOP_PLAYBACK_RECORDED_VEHICLE(Entity p0)`
#[doc(alias = "STOP_PLAYBACK_RECORDED_VEHICLE")]
#[doc(alias = "StopPlaybackRecordedVehicle")]
#[inline]
pub fn stop_playback_recorded_vehicle(p0: Entity) {
    invoke(0x528B413D75A2E3E8, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::SUPPRESS_NEONS_ON_VEHICLE` — Native ID `0x2D3301DFFC5A2B99` (`inferred-medium`).
///
/// - FiveM Lua alias: `SuppressNeonsOnVehicle`
/// - C++ signature: `void SUPPRESS_NEONS_ON_VEHICLE(Entity p0, BOOL p1)`
#[doc(alias = "SUPPRESS_NEONS_ON_VEHICLE")]
#[doc(alias = "SuppressNeonsOnVehicle")]
#[inline]
pub fn suppress_neons_on_vehicle(p0: Entity, p1: bool) {
    invoke(0x2D3301DFFC5A2B99, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::TRACK_VEHICLE_VISIBILITY` — Native ID `0x868063AAEC38E430` (`inferred-medium`).
///
/// - FiveM Lua alias: `TrackVehicleVisibility`
/// - C++ signature: `void TRACK_VEHICLE_VISIBILITY(Entity p0)`
#[doc(alias = "TRACK_VEHICLE_VISIBILITY")]
#[doc(alias = "TrackVehicleVisibility")]
#[inline]
pub fn track_vehicle_visibility(p0: Entity) {
    invoke(0x868063AAEC38E430, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::VI_CREATE_VEHICLE_ASYNC` — Native ID `0xE964952958DEF7B3` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViCreateVehicleAsync`
/// - C++ signature: `Any VI_CREATE_VEHICLE_ASYNC(Any p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, int p13)`
#[doc(alias = "VI_CREATE_VEHICLE_ASYNC")]
#[doc(alias = "ViCreateVehicleAsync")]
#[inline]
pub fn vi_create_vehicle_async(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: i32) -> Any {
    invoke(0xE964952958DEF7B3, |args| {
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
    })
}

/// `VEHICLE::_0x00D76C63BC94B752` — Native ID `0x00D76C63BC94B752` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x00D76C63BC94B752`
/// - C++ signature: `void _0x00D76C63BC94B752(Entity p0, BOOL p1)`
#[doc(alias = "_0x00D76C63BC94B752")]
#[doc(alias = "N_0x00D76C63BC94B752")]
#[inline]
pub fn _0x00d76c63bc94b752(p0: Entity, p1: bool) {
    invoke(0x00D76C63BC94B752, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x039B66B0C22181AA` — Native ID `0x039B66B0C22181AA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x039B66B0C22181AA`
/// - C++ signature: `void _0x039B66B0C22181AA(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x039B66B0C22181AA")]
#[doc(alias = "N_0x039B66B0C22181AA")]
#[inline]
pub fn _0x039b66b0c22181aa(p0: Entity, p1: i32, p2: bool) {
    invoke(0x039B66B0C22181AA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x045FA25F3C663376` — Native ID `0x045FA25F3C663376` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x045FA25F3C663376`
/// - C++ signature: `void _0x045FA25F3C663376(Entity p0, BOOL p1)`
#[doc(alias = "_0x045FA25F3C663376")]
#[doc(alias = "N_0x045FA25F3C663376")]
#[inline]
pub fn _0x045fa25f3c663376(p0: Entity, p1: bool) {
    invoke(0x045FA25F3C663376, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x04EAE2A0D72C38BF` — Native ID `0x04EAE2A0D72C38BF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x04EAE2A0D72C38BF`
/// - C++ signature: `void _0x04EAE2A0D72C38BF(Entity p0, BOOL p1)`
#[doc(alias = "_0x04EAE2A0D72C38BF")]
#[doc(alias = "N_0x04EAE2A0D72C38BF")]
#[inline]
pub fn _0x04eae2a0d72c38bf(p0: Entity, p1: bool) {
    invoke(0x04EAE2A0D72C38BF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x05FF605F3F8037EC` — Native ID `0x05FF605F3F8037EC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x05FF605F3F8037EC`
/// - C++ signature: `void _0x05FF605F3F8037EC(int p0)`
#[doc(alias = "_0x05FF605F3F8037EC")]
#[doc(alias = "N_0x05FF605F3F8037EC")]
#[inline]
pub fn _0x05ff605f3f8037ec(p0: i32) {
    invoke(0x05FF605F3F8037EC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x065EEE33E7F82B83` — Native ID `0x065EEE33E7F82B83` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x065EEE33E7F82B83`
/// - C++ signature: `BOOL _0x065EEE33E7F82B83(Entity p0)`
#[doc(alias = "_0x065EEE33E7F82B83")]
#[doc(alias = "N_0x065EEE33E7F82B83")]
#[inline]
pub fn _0x065eee33e7f82b83(p0: Entity) -> bool {
    invoke(0x065EEE33E7F82B83, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x066BB7701A1F08A3` — Native ID `0x066BB7701A1F08A3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x066BB7701A1F08A3`
/// - C++ signature: `void _0x066BB7701A1F08A3(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x066BB7701A1F08A3")]
#[doc(alias = "N_0x066BB7701A1F08A3")]
#[inline]
pub fn _0x066bb7701a1f08a3(p0: Entity, p1: i32, p2: bool) {
    invoke(0x066BB7701A1F08A3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x070E39257F4E0EF0` — Native ID `0x070E39257F4E0EF0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x070E39257F4E0EF0`
/// - C++ signature: `BOOL _0x070E39257F4E0EF0(Entity p0)`
#[doc(alias = "_0x070E39257F4E0EF0")]
#[doc(alias = "N_0x070E39257F4E0EF0")]
#[inline]
pub fn _0x070e39257f4e0ef0(p0: Entity) -> bool {
    invoke(0x070E39257F4E0EF0, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x07B4887FF02E094C` — Native ID `0x07B4887FF02E094C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x07B4887FF02E094C`
/// - C++ signature: `BOOL _0x07B4887FF02E094C(Entity p0)`
#[doc(alias = "_0x07B4887FF02E094C")]
#[doc(alias = "N_0x07B4887FF02E094C")]
#[inline]
pub fn _0x07b4887ff02e094c(p0: Entity) -> bool {
    invoke(0x07B4887FF02E094C, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x08DEC77710F86AAA` — Native ID `0x08DEC77710F86AAA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x08DEC77710F86AAA`
/// - C++ signature: `float _0x08DEC77710F86AAA(Entity p0)`
#[doc(alias = "_0x08DEC77710F86AAA")]
#[doc(alias = "N_0x08DEC77710F86AAA")]
#[inline]
pub fn _0x08dec77710f86aaa(p0: Entity) -> f32 {
    invoke(0x08DEC77710F86AAA, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x098A5D55219FEBD4` — Native ID `0x098A5D55219FEBD4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x098A5D55219FEBD4`
/// - C++ signature: `float _0x098A5D55219FEBD4(Entity p0, int p1)`
#[doc(alias = "_0x098A5D55219FEBD4")]
#[doc(alias = "N_0x098A5D55219FEBD4")]
#[inline]
pub fn _0x098a5d55219febd4(p0: Entity, p1: i32) -> f32 {
    invoke(0x098A5D55219FEBD4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x09BC1070B32D8BD9` — Native ID `0x09BC1070B32D8BD9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x09BC1070B32D8BD9`
/// - C++ signature: `void _0x09BC1070B32D8BD9(Entity p0, BOOL p1)`
#[doc(alias = "_0x09BC1070B32D8BD9")]
#[doc(alias = "N_0x09BC1070B32D8BD9")]
#[inline]
pub fn _0x09bc1070b32d8bd9(p0: Entity, p1: bool) {
    invoke(0x09BC1070B32D8BD9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x0B586D9EFBE0BE69` — Native ID `0x0B586D9EFBE0BE69` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0B586D9EFBE0BE69`
/// - C++ signature: `Hash _0x0B586D9EFBE0BE69(Entity p0)`
#[doc(alias = "_0x0B586D9EFBE0BE69")]
#[doc(alias = "N_0x0B586D9EFBE0BE69")]
#[inline]
pub fn _0x0b586d9efbe0be69(p0: Entity) -> Hash {
    invoke(0x0B586D9EFBE0BE69, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x0E6AB09603F21411` — Native ID `0x0E6AB09603F21411` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0E6AB09603F21411`
/// - C++ signature: `void _0x0E6AB09603F21411(float p0)`
#[doc(alias = "_0x0E6AB09603F21411")]
#[doc(alias = "N_0x0E6AB09603F21411")]
#[inline]
pub fn _0x0e6ab09603f21411(p0: f32) {
    invoke(0x0E6AB09603F21411, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x0EF09C0BCE05C4AD` — Native ID `0x0EF09C0BCE05C4AD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0EF09C0BCE05C4AD`
/// - C++ signature: `void _0x0EF09C0BCE05C4AD(Entity p0, BOOL p1)`
#[doc(alias = "_0x0EF09C0BCE05C4AD")]
#[doc(alias = "N_0x0EF09C0BCE05C4AD")]
#[inline]
pub fn _0x0ef09c0bce05c4ad(p0: Entity, p1: bool) {
    invoke(0x0EF09C0BCE05C4AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x0F456975F69039B3` — Native ID `0x0F456975F69039B3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0F456975F69039B3`
/// - C++ signature: `void _0x0F456975F69039B3(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x0F456975F69039B3")]
#[doc(alias = "N_0x0F456975F69039B3")]
#[inline]
pub fn _0x0f456975f69039b3(p0: Entity, p1: i32, p2: bool) {
    invoke(0x0F456975F69039B3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x0FD8AD026B6D9320` — Native ID `0x0FD8AD026B6D9320` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0FD8AD026B6D9320`
/// - C++ signature: `BOOL _0x0FD8AD026B6D9320(Entity p0)`
#[doc(alias = "_0x0FD8AD026B6D9320")]
#[doc(alias = "N_0x0FD8AD026B6D9320")]
#[inline]
pub fn _0x0fd8ad026b6d9320(p0: Entity) -> bool {
    invoke(0x0FD8AD026B6D9320, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x0FF237CD046BCD0F` — Native ID `0x0FF237CD046BCD0F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0FF237CD046BCD0F`
/// - C++ signature: `void _0x0FF237CD046BCD0F(Entity p0, BOOL p1)`
#[doc(alias = "_0x0FF237CD046BCD0F")]
#[doc(alias = "N_0x0FF237CD046BCD0F")]
#[inline]
pub fn _0x0ff237cd046bcd0f(p0: Entity, p1: bool) {
    invoke(0x0FF237CD046BCD0F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x0FFFB09603F21411` — Native ID `0x0FFFB09603F21411` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0FFFB09603F21411`
/// - C++ signature: `void _0x0FFFB09603F21411()`
#[doc(alias = "_0x0FFFB09603F21411")]
#[doc(alias = "N_0x0FFFB09603F21411")]
#[inline]
pub fn _0x0fffb09603f21411() {
    invoke(0x0FFFB09603F21411, |_| {})
}

/// `VEHICLE::_0x10BB3CFC3250A9D5` — Native ID `0x10BB3CFC3250A9D5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x10BB3CFC3250A9D5`
/// - C++ signature: `void _0x10BB3CFC3250A9D5(Entity p0, BOOL p1, BOOL p2, BOOL p3, BOOL p4)`
#[doc(alias = "_0x10BB3CFC3250A9D5")]
#[doc(alias = "N_0x10BB3CFC3250A9D5")]
#[inline]
pub fn _0x10bb3cfc3250a9d5(p0: Entity, p1: bool, p2: bool, p3: bool, p4: bool) {
    invoke(0x10BB3CFC3250A9D5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::_0x112FE25D2FF11EC7` — Native ID `0x112FE25D2FF11EC7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x112FE25D2FF11EC7`
/// - C++ signature: `void _0x112FE25D2FF11EC7(Entity p0, float p1)`
#[doc(alias = "_0x112FE25D2FF11EC7")]
#[doc(alias = "N_0x112FE25D2FF11EC7")]
#[inline]
pub fn _0x112fe25d2ff11ec7(p0: Entity, p1: f32) {
    invoke(0x112FE25D2FF11EC7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x119635536CC86D8E` — Native ID `0x119635536CC86D8E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x119635536CC86D8E`
/// - C++ signature: `void _0x119635536CC86D8E(Entity p0, BOOL p1)`
#[doc(alias = "_0x119635536CC86D8E")]
#[doc(alias = "N_0x119635536CC86D8E")]
#[inline]
pub fn _0x119635536cc86d8e(p0: Entity, p1: bool) {
    invoke(0x119635536CC86D8E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x13BA7A0C119878CD` — Native ID `0x13BA7A0C119878CD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x13BA7A0C119878CD`
/// - C++ signature: `void _0x13BA7A0C119878CD(Entity p0, Entity p1, float p2, float p3)`
#[doc(alias = "_0x13BA7A0C119878CD")]
#[doc(alias = "N_0x13BA7A0C119878CD")]
#[inline]
pub fn _0x13ba7a0c119878cd(p0: Entity, p1: Entity, p2: f32, p3: f32) {
    invoke(0x13BA7A0C119878CD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::_0x13D369A3CA56FC2B` — Native ID `0x13D369A3CA56FC2B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x13D369A3CA56FC2B`
/// - C++ signature: `BOOL _0x13D369A3CA56FC2B(Entity p0)`
#[doc(alias = "_0x13D369A3CA56FC2B")]
#[doc(alias = "N_0x13D369A3CA56FC2B")]
#[inline]
pub fn _0x13d369a3ca56fc2b(p0: Entity) -> bool {
    invoke(0x13D369A3CA56FC2B, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x13F607AA1635F0E1` — Native ID `0x13F607AA1635F0E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x13F607AA1635F0E1`
/// - C++ signature: `void _0x13F607AA1635F0E1(Entity p0, float p1)`
#[doc(alias = "_0x13F607AA1635F0E1")]
#[doc(alias = "N_0x13F607AA1635F0E1")]
#[inline]
pub fn _0x13f607aa1635f0e1(p0: Entity, p1: f32) {
    invoke(0x13F607AA1635F0E1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x1440C81C22EFF31E` — Native ID `0x1440C81C22EFF31E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1440C81C22EFF31E`
/// - C++ signature: `void _0x1440C81C22EFF31E(Entity p0, BOOL p1)`
#[doc(alias = "_0x1440C81C22EFF31E")]
#[doc(alias = "N_0x1440C81C22EFF31E")]
#[inline]
pub fn _0x1440c81c22eff31e(p0: Entity, p1: bool) {
    invoke(0x1440C81C22EFF31E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x148D253A58F70D6A` — Native ID `0x148D253A58F70D6A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x148D253A58F70D6A`
/// - C++ signature: `void _0x148D253A58F70D6A(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x148D253A58F70D6A")]
#[doc(alias = "N_0x148D253A58F70D6A")]
#[inline]
pub fn _0x148d253a58f70d6a(p0: Entity, p1: i32, p2: bool) {
    invoke(0x148D253A58F70D6A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x14E5F2782BB15189` — Native ID `0x14E5F2782BB15189` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x14E5F2782BB15189`
/// - C++ signature: `BOOL _0x14E5F2782BB15189(Entity p0, int p1, int p2)`
#[doc(alias = "_0x14E5F2782BB15189")]
#[doc(alias = "N_0x14E5F2782BB15189")]
#[inline]
pub fn _0x14e5f2782bb15189(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x14E5F2782BB15189, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x1595C752D7F33290` — Native ID `0x1595C752D7F33290` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1595C752D7F33290`
/// - C++ signature: `BOOL _0x1595C752D7F33290(Entity p0)`
#[doc(alias = "_0x1595C752D7F33290")]
#[doc(alias = "N_0x1595C752D7F33290")]
#[inline]
pub fn _0x1595c752d7f33290(p0: Entity) -> bool {
    invoke(0x1595C752D7F33290, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x15A8D414E7A35DC4` — Native ID `0x15A8D414E7A35DC4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x15A8D414E7A35DC4`
/// - C++ signature: `void _0x15A8D414E7A35DC4(Entity p0, float p1)`
#[doc(alias = "_0x15A8D414E7A35DC4")]
#[doc(alias = "N_0x15A8D414E7A35DC4")]
#[inline]
pub fn _0x15a8d414e7a35dc4(p0: Entity, p1: f32) {
    invoke(0x15A8D414E7A35DC4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x15E60C8CAACBDB32` — Native ID `0x15E60C8CAACBDB32` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x15E60C8CAACBDB32`
/// - C++ signature: `BOOL _0x15E60C8CAACBDB32(int p0)`
#[doc(alias = "_0x15E60C8CAACBDB32")]
#[doc(alias = "N_0x15E60C8CAACBDB32")]
#[inline]
pub fn _0x15e60c8caacbdb32(p0: i32) -> bool {
    invoke(0x15E60C8CAACBDB32, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x1721E2C44D50D142` — Native ID `0x1721E2C44D50D142` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1721E2C44D50D142`
/// - C++ signature: `float _0x1721E2C44D50D142(Entity p0, BOOL p1)`
#[doc(alias = "_0x1721E2C44D50D142")]
#[doc(alias = "N_0x1721E2C44D50D142")]
#[inline]
pub fn _0x1721e2c44d50d142(p0: Entity, p1: bool) -> f32 {
    invoke(0x1721E2C44D50D142, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x175210AED6D16017` — Native ID `0x175210AED6D16017` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x175210AED6D16017`
/// - C++ signature: `void _0x175210AED6D16017(Entity p0, float p1)`
#[doc(alias = "_0x175210AED6D16017")]
#[doc(alias = "N_0x175210AED6D16017")]
#[inline]
pub fn _0x175210aed6d16017(p0: Entity, p1: f32) {
    invoke(0x175210AED6D16017, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x1782B2A3176DB5F1` — Native ID `0x1782B2A3176DB5F1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1782B2A3176DB5F1`
/// - C++ signature: `void _0x1782B2A3176DB5F1(Entity p0, Entity p1)`
#[doc(alias = "_0x1782B2A3176DB5F1")]
#[doc(alias = "N_0x1782B2A3176DB5F1")]
#[inline]
pub fn _0x1782b2a3176db5f1(p0: Entity, p1: Entity) {
    invoke(0x1782B2A3176DB5F1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x1A7C08EC2F2AD549` — Native ID `0x1A7C08EC2F2AD549` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1A7C08EC2F2AD549`
/// - C++ signature: `BOOL _0x1A7C08EC2F2AD549(Entity p0, Entity p1)`
#[doc(alias = "_0x1A7C08EC2F2AD549")]
#[doc(alias = "N_0x1A7C08EC2F2AD549")]
#[inline]
pub fn _0x1a7c08ec2f2ad549(p0: Entity, p1: Entity) -> bool {
    invoke(0x1A7C08EC2F2AD549, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x1AE2DB228675D0A9` — Native ID `0x1AE2DB228675D0A9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1AE2DB228675D0A9`
/// - C++ signature: `void _0x1AE2DB228675D0A9(Entity p0, BOOL p1)`
#[doc(alias = "_0x1AE2DB228675D0A9")]
#[doc(alias = "N_0x1AE2DB228675D0A9")]
#[inline]
pub fn _0x1ae2db228675d0a9(p0: Entity, p1: bool) {
    invoke(0x1AE2DB228675D0A9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x1B34698A7F7E8794` — Native ID `0x1B34698A7F7E8794` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1B34698A7F7E8794`
/// - C++ signature: `void _0x1B34698A7F7E8794(Entity p0, int p1)`
#[doc(alias = "_0x1B34698A7F7E8794")]
#[doc(alias = "N_0x1B34698A7F7E8794")]
#[inline]
pub fn _0x1b34698a7f7e8794(p0: Entity, p1: i32) {
    invoke(0x1B34698A7F7E8794, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x1B9107B9A2DDFF65` — Native ID `0x1B9107B9A2DDFF65` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1B9107B9A2DDFF65`
/// - C++ signature: `void _0x1B9107B9A2DDFF65(Entity p0, BOOL p1)`
#[doc(alias = "_0x1B9107B9A2DDFF65")]
#[doc(alias = "N_0x1B9107B9A2DDFF65")]
#[inline]
pub fn _0x1b9107b9a2ddff65(p0: Entity, p1: bool) {
    invoke(0x1B9107B9A2DDFF65, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x1CCF9BB8A9653CFA` — Native ID `0x1CCF9BB8A9653CFA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1CCF9BB8A9653CFA`
/// - C++ signature: `BOOL _0x1CCF9BB8A9653CFA(Entity p0, int p1)`
#[doc(alias = "_0x1CCF9BB8A9653CFA")]
#[doc(alias = "N_0x1CCF9BB8A9653CFA")]
#[inline]
pub fn _0x1ccf9bb8a9653cfa(p0: Entity, p1: i32) -> bool {
    invoke(0x1CCF9BB8A9653CFA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x214452E3787C9FCD` — Native ID `0x214452E3787C9FCD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x214452E3787C9FCD`
/// - C++ signature: `void _0x214452E3787C9FCD(Entity p0, BOOL p1)`
#[doc(alias = "_0x214452E3787C9FCD")]
#[doc(alias = "N_0x214452E3787C9FCD")]
#[inline]
pub fn _0x214452e3787c9fcd(p0: Entity, p1: bool) {
    invoke(0x214452E3787C9FCD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x219079AB3CB207EC` — Native ID `0x219079AB3CB207EC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x219079AB3CB207EC`
/// - C++ signature: `BOOL _0x219079AB3CB207EC(Entity p0)`
#[doc(alias = "_0x219079AB3CB207EC")]
#[doc(alias = "N_0x219079AB3CB207EC")]
#[inline]
pub fn _0x219079ab3cb207ec(p0: Entity) -> bool {
    invoke(0x219079AB3CB207EC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x2190BED3ECEB9AE7` — Native ID `0x2190BED3ECEB9AE7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2190BED3ECEB9AE7`
/// - C++ signature: `void _0x2190BED3ECEB9AE7(Entity p0, float p1, BOOL p2)`
#[doc(alias = "_0x2190BED3ECEB9AE7")]
#[doc(alias = "N_0x2190BED3ECEB9AE7")]
#[inline]
pub fn _0x2190bed3eceb9ae7(p0: Entity, p1: f32, p2: bool) {
    invoke(0x2190BED3ECEB9AE7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x22975C2F98FC759A` — Native ID `0x22975C2F98FC759A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x22975C2F98FC759A`
/// - C++ signature: `void _0x22975C2F98FC759A(int p0, int p1)`
#[doc(alias = "_0x22975C2F98FC759A")]
#[doc(alias = "N_0x22975C2F98FC759A")]
#[inline]
pub fn _0x22975c2f98fc759a(p0: i32, p1: i32) {
    invoke(0x22975C2F98FC759A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x22DE892D5313DC2E` — Native ID `0x22DE892D5313DC2E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x22DE892D5313DC2E`
/// - C++ signature: `BOOL _0x22DE892D5313DC2E(Entity p0)`
#[doc(alias = "_0x22DE892D5313DC2E")]
#[doc(alias = "N_0x22DE892D5313DC2E")]
#[inline]
pub fn _0x22de892d5313dc2e(p0: Entity) -> bool {
    invoke(0x22DE892D5313DC2E, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x23ABD12A62A2B452` — Native ID `0x23ABD12A62A2B452` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x23ABD12A62A2B452`
/// - C++ signature: `Any _0x23ABD12A62A2B452(Any p0)`
#[doc(alias = "_0x23ABD12A62A2B452")]
#[doc(alias = "N_0x23ABD12A62A2B452")]
#[inline]
pub fn _0x23abd12a62a2b452(p0: Any) -> Any {
    invoke(0x23ABD12A62A2B452, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x23E82748BCEE97B8` — Native ID `0x23E82748BCEE97B8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x23E82748BCEE97B8`
/// - C++ signature: `void _0x23E82748BCEE97B8(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "_0x23E82748BCEE97B8")]
#[doc(alias = "N_0x23E82748BCEE97B8")]
#[inline]
pub fn _0x23e82748bcee97b8(p0: Entity, p1: i32, p2: i32, p3: i32) {
    invoke(0x23E82748BCEE97B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::_0x2476D3254738006C` — Native ID `0x2476D3254738006C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2476D3254738006C`
/// - C++ signature: `void _0x2476D3254738006C(Entity p0, int p1)`
#[doc(alias = "_0x2476D3254738006C")]
#[doc(alias = "N_0x2476D3254738006C")]
#[inline]
pub fn _0x2476d3254738006c(p0: Entity, p1: i32) {
    invoke(0x2476D3254738006C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x251E01C350C5B397` — Native ID `0x251E01C350C5B397` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x251E01C350C5B397`
/// - C++ signature: `void _0x251E01C350C5B397(Entity p0, BOOL p1)`
#[doc(alias = "_0x251E01C350C5B397")]
#[doc(alias = "N_0x251E01C350C5B397")]
#[inline]
pub fn _0x251e01c350c5b397(p0: Entity, p1: bool) {
    invoke(0x251E01C350C5B397, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x25E1A7CCE49C0CF5` — Native ID `0x25E1A7CCE49C0CF5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x25E1A7CCE49C0CF5`
/// - C++ signature: `void _0x25E1A7CCE49C0CF5(Entity p0, BOOL p1)`
#[doc(alias = "_0x25E1A7CCE49C0CF5")]
#[doc(alias = "N_0x25E1A7CCE49C0CF5")]
#[inline]
pub fn _0x25e1a7cce49c0cf5(p0: Entity, p1: bool) {
    invoke(0x25E1A7CCE49C0CF5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x266536A8D986F4B2` — Native ID `0x266536A8D986F4B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x266536A8D986F4B2`
/// - C++ signature: `void _0x266536A8D986F4B2(Any p0)`
#[doc(alias = "_0x266536A8D986F4B2")]
#[doc(alias = "N_0x266536A8D986F4B2")]
#[inline]
pub fn _0x266536a8d986f4b2(p0: Any) {
    invoke(0x266536A8D986F4B2, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x26C8AB6462ED073B` — Native ID `0x26C8AB6462ED073B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x26C8AB6462ED073B`
/// - C++ signature: `void _0x26C8AB6462ED073B(Entity p0, int p1)`
#[doc(alias = "_0x26C8AB6462ED073B")]
#[doc(alias = "N_0x26C8AB6462ED073B")]
#[inline]
pub fn _0x26c8ab6462ed073b(p0: Entity, p1: i32) {
    invoke(0x26C8AB6462ED073B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x295D8BE7A3545C70` — Native ID `0x295D8BE7A3545C70` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x295D8BE7A3545C70`
/// - C++ signature: `Hash _0x295D8BE7A3545C70(Any p0)`
#[doc(alias = "_0x295D8BE7A3545C70")]
#[doc(alias = "N_0x295D8BE7A3545C70")]
#[inline]
pub fn _0x295d8be7a3545c70(p0: Any) -> Hash {
    invoke(0x295D8BE7A3545C70, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x2A7DC0588CE58015` — Native ID `0x2A7DC0588CE58015` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2A7DC0588CE58015`
/// - C++ signature: `BOOL _0x2A7DC0588CE58015(Entity p0)`
#[doc(alias = "_0x2A7DC0588CE58015")]
#[doc(alias = "N_0x2A7DC0588CE58015")]
#[inline]
pub fn _0x2a7dc0588ce58015(p0: Entity) -> bool {
    invoke(0x2A7DC0588CE58015, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x2B88CDD863B13AF6` — Native ID `0x2B88CDD863B13AF6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2B88CDD863B13AF6`
/// - C++ signature: `void _0x2B88CDD863B13AF6(Entity p0, int p1)`
#[doc(alias = "_0x2B88CDD863B13AF6")]
#[doc(alias = "N_0x2B88CDD863B13AF6")]
#[inline]
pub fn _0x2b88cdd863b13af6(p0: Entity, p1: i32) {
    invoke(0x2B88CDD863B13AF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x2BDACD959D4223F0` — Native ID `0x2BDACD959D4223F0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2BDACD959D4223F0`
/// - C++ signature: `BOOL _0x2BDACD959D4223F0(Entity p0)`
#[doc(alias = "_0x2BDACD959D4223F0")]
#[doc(alias = "N_0x2BDACD959D4223F0")]
#[inline]
pub fn _0x2bdacd959d4223f0(p0: Entity) -> bool {
    invoke(0x2BDACD959D4223F0, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x2C292C22B1BE19CE` — Native ID `0x2C292C22B1BE19CE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2C292C22B1BE19CE`
/// - C++ signature: `void _0x2C292C22B1BE19CE(int p0)`
#[doc(alias = "_0x2C292C22B1BE19CE")]
#[doc(alias = "N_0x2C292C22B1BE19CE")]
#[inline]
pub fn _0x2c292c22b1be19ce(p0: i32) {
    invoke(0x2C292C22B1BE19CE, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x2CA2B25AA4F2F072` — Native ID `0x2CA2B25AA4F2F072` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2CA2B25AA4F2F072`
/// - C++ signature: `void _0x2CA2B25AA4F2F072(Entity p0)`
#[doc(alias = "_0x2CA2B25AA4F2F072")]
#[doc(alias = "N_0x2CA2B25AA4F2F072")]
#[inline]
pub fn _0x2ca2b25aa4f2f072(p0: Entity) {
    invoke(0x2CA2B25AA4F2F072, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x2EC822AA99C53D68` — Native ID `0x2EC822AA99C53D68` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2EC822AA99C53D68`
/// - C++ signature: `void _0x2EC822AA99C53D68(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x2EC822AA99C53D68")]
#[doc(alias = "N_0x2EC822AA99C53D68")]
#[inline]
pub fn _0x2ec822aa99c53d68(p0: Entity, p1: i32, p2: bool) {
    invoke(0x2EC822AA99C53D68, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x2FD5AD18F566B6A4` — Native ID `0x2FD5AD18F566B6A4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2FD5AD18F566B6A4`
/// - C++ signature: `void _0x2FD5AD18F566B6A4(int p0, int p1, int p2)`
#[doc(alias = "_0x2FD5AD18F566B6A4")]
#[doc(alias = "N_0x2FD5AD18F566B6A4")]
#[inline]
pub fn _0x2fd5ad18f566b6a4(p0: i32, p1: i32, p2: i32) {
    invoke(0x2FD5AD18F566B6A4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x322DBCF7D628E999` — Native ID `0x322DBCF7D628E999` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x322DBCF7D628E999`
/// - C++ signature: `void _0x322DBCF7D628E999(Entity p0, int p1, BOOL p2, int p3, int p4)`
#[doc(alias = "_0x322DBCF7D628E999")]
#[doc(alias = "N_0x322DBCF7D628E999")]
#[inline]
pub fn _0x322dbcf7d628e999(p0: Entity, p1: i32, p2: bool, p3: i32, p4: i32) {
    invoke(0x322DBCF7D628E999, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::_0x3B8DE6D73078E050` — Native ID `0x3B8DE6D73078E050` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3B8DE6D73078E050`
/// - C++ signature: `BOOL _0x3B8DE6D73078E050(Entity p0)`
#[doc(alias = "_0x3B8DE6D73078E050")]
#[doc(alias = "N_0x3B8DE6D73078E050")]
#[inline]
pub fn _0x3b8de6d73078e050(p0: Entity) -> bool {
    invoke(0x3B8DE6D73078E050, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x3C606152DC93FBC2` — Native ID `0x3C606152DC93FBC2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3C606152DC93FBC2`
/// - C++ signature: `BOOL _0x3C606152DC93FBC2(Entity p0)`
#[doc(alias = "_0x3C606152DC93FBC2")]
#[doc(alias = "N_0x3C606152DC93FBC2")]
#[inline]
pub fn _0x3c606152dc93fbc2(p0: Entity) -> bool {
    invoke(0x3C606152DC93FBC2, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x3C78FFBE0EB10A9B` — Native ID `0x3C78FFBE0EB10A9B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3C78FFBE0EB10A9B`
/// - C++ signature: `BOOL _0x3C78FFBE0EB10A9B(Entity p0)`
#[doc(alias = "_0x3C78FFBE0EB10A9B")]
#[doc(alias = "N_0x3C78FFBE0EB10A9B")]
#[inline]
pub fn _0x3c78ffbe0eb10a9b(p0: Entity) -> bool {
    invoke(0x3C78FFBE0EB10A9B, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x3D4DCE627CB666A2` — Native ID `0x3D4DCE627CB666A2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3D4DCE627CB666A2`
/// - C++ signature: `void _0x3D4DCE627CB666A2(Entity p0, BOOL p1)`
#[doc(alias = "_0x3D4DCE627CB666A2")]
#[doc(alias = "N_0x3D4DCE627CB666A2")]
#[inline]
pub fn _0x3d4dce627cb666a2(p0: Entity, p1: bool) {
    invoke(0x3D4DCE627CB666A2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x3DF58423E9949391` — Native ID `0x3DF58423E9949391` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3DF58423E9949391`
/// - C++ signature: `void _0x3DF58423E9949391(Entity p0, BOOL p1)`
#[doc(alias = "_0x3DF58423E9949391")]
#[doc(alias = "N_0x3DF58423E9949391")]
#[inline]
pub fn _0x3df58423e9949391(p0: Entity, p1: bool) {
    invoke(0x3DF58423E9949391, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x40522ACF0F6C96B9` — Native ID `0x40522ACF0F6C96B9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x40522ACF0F6C96B9`
/// - C++ signature: `void _0x40522ACF0F6C96B9(BOOL p0)`
#[doc(alias = "_0x40522ACF0F6C96B9")]
#[doc(alias = "N_0x40522ACF0F6C96B9")]
#[inline]
pub fn _0x40522acf0f6c96b9(p0: bool) {
    invoke(0x40522ACF0F6C96B9, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x40A1B1F0CA052032` — Native ID `0x40A1B1F0CA052032` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x40A1B1F0CA052032`
/// - C++ signature: `int _0x40A1B1F0CA052032(int p0)`
#[doc(alias = "_0x40A1B1F0CA052032")]
#[doc(alias = "N_0x40A1B1F0CA052032")]
#[inline]
pub fn _0x40a1b1f0ca052032(p0: i32) -> i32 {
    invoke(0x40A1B1F0CA052032, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x422CD0CBFB0FA862` — Native ID `0x422CD0CBFB0FA862` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x422CD0CBFB0FA862`
/// - C++ signature: `void _0x422CD0CBFB0FA862(Entity p0)`
#[doc(alias = "_0x422CD0CBFB0FA862")]
#[doc(alias = "N_0x422CD0CBFB0FA862")]
#[inline]
pub fn _0x422cd0cbfb0fa862(p0: Entity) {
    invoke(0x422CD0CBFB0FA862, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x4234BF4A3F9303AB` — Native ID `0x4234BF4A3F9303AB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4234BF4A3F9303AB`
/// - C++ signature: `void _0x4234BF4A3F9303AB(int p0, int p1)`
#[doc(alias = "_0x4234BF4A3F9303AB")]
#[doc(alias = "N_0x4234BF4A3F9303AB")]
#[inline]
pub fn _0x4234bf4a3f9303ab(p0: i32, p1: i32) {
    invoke(0x4234BF4A3F9303AB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x44910DF88ADCA835` — Native ID `0x44910DF88ADCA835` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x44910DF88ADCA835`
/// - C++ signature: `void _0x44910DF88ADCA835(Entity p0, int p1, float p2, float p3)`
#[doc(alias = "_0x44910DF88ADCA835")]
#[doc(alias = "N_0x44910DF88ADCA835")]
#[inline]
pub fn _0x44910df88adca835(p0: Entity, p1: i32, p2: f32, p3: f32) {
    invoke(0x44910DF88ADCA835, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::_0x44C7D18B3358FD04` — Native ID `0x44C7D18B3358FD04` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x44C7D18B3358FD04`
/// - C++ signature: `float _0x44C7D18B3358FD04(Entity p0)`
#[doc(alias = "_0x44C7D18B3358FD04")]
#[doc(alias = "N_0x44C7D18B3358FD04")]
#[inline]
pub fn _0x44c7d18b3358fd04(p0: Entity) -> f32 {
    invoke(0x44C7D18B3358FD04, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x482590AB1FA75036` — Native ID `0x482590AB1FA75036` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x482590AB1FA75036`
/// - C++ signature: `Entity _0x482590AB1FA75036(Entity p0)`
#[doc(alias = "_0x482590AB1FA75036")]
#[doc(alias = "N_0x482590AB1FA75036")]
#[inline]
pub fn _0x482590ab1fa75036(p0: Entity) -> Entity {
    invoke(0x482590AB1FA75036, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x48E24B3273B0167D` — Native ID `0x48E24B3273B0167D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48E24B3273B0167D`
/// - C++ signature: `void _0x48E24B3273B0167D(float p0)`
#[doc(alias = "_0x48E24B3273B0167D")]
#[doc(alias = "N_0x48E24B3273B0167D")]
#[inline]
pub fn _0x48e24b3273b0167d(p0: f32) {
    invoke(0x48E24B3273B0167D, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x49332DB0E89E355E` — Native ID `0x49332DB0E89E355E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x49332DB0E89E355E`
/// - C++ signature: `BOOL _0x49332DB0E89E355E(Entity p0, int p1)`
#[doc(alias = "_0x49332DB0E89E355E")]
#[doc(alias = "N_0x49332DB0E89E355E")]
#[inline]
pub fn _0x49332db0e89e355e(p0: Entity, p1: i32) -> bool {
    invoke(0x49332DB0E89E355E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x4A445400B6B64704` — Native ID `0x4A445400B6B64704` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4A445400B6B64704`
/// - C++ signature: `BOOL _0x4A445400B6B64704(Entity p0, Any p1)`
#[doc(alias = "_0x4A445400B6B64704")]
#[doc(alias = "N_0x4A445400B6B64704")]
#[inline]
pub fn _0x4a445400b6b64704(p0: Entity, p1: Any) -> bool {
    invoke(0x4A445400B6B64704, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x4AF6ED37F0E84EF1` — Native ID `0x4AF6ED37F0E84EF1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4AF6ED37F0E84EF1`
/// - C++ signature: `BOOL _0x4AF6ED37F0E84EF1(int p0)`
#[doc(alias = "_0x4AF6ED37F0E84EF1")]
#[doc(alias = "N_0x4AF6ED37F0E84EF1")]
#[inline]
pub fn _0x4af6ed37f0e84ef1(p0: i32) -> bool {
    invoke(0x4AF6ED37F0E84EF1, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x4B9F42360C260690` — Native ID `0x4B9F42360C260690` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4B9F42360C260690`
/// - C++ signature: `void _0x4B9F42360C260690(BOOL p0)`
#[doc(alias = "_0x4B9F42360C260690")]
#[doc(alias = "N_0x4B9F42360C260690")]
#[inline]
pub fn _0x4b9f42360c260690(p0: bool) {
    invoke(0x4B9F42360C260690, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x4BBD850EEB898E4A` — Native ID `0x4BBD850EEB898E4A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4BBD850EEB898E4A`
/// - C++ signature: `void _0x4BBD850EEB898E4A(Entity p0, BOOL p1)`
#[doc(alias = "_0x4BBD850EEB898E4A")]
#[doc(alias = "N_0x4BBD850EEB898E4A")]
#[inline]
pub fn _0x4bbd850eeb898e4a(p0: Entity, p1: bool) {
    invoke(0x4BBD850EEB898E4A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x4CA90C91B5999C20` — Native ID `0x4CA90C91B5999C20` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4CA90C91B5999C20`
/// - C++ signature: `BOOL _0x4CA90C91B5999C20(Entity p0)`
#[doc(alias = "_0x4CA90C91B5999C20")]
#[doc(alias = "N_0x4CA90C91B5999C20")]
#[inline]
pub fn _0x4ca90c91b5999c20(p0: Entity) -> bool {
    invoke(0x4CA90C91B5999C20, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x4F5D183C846CFE99` — Native ID `0x4F5D183C846CFE99` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4F5D183C846CFE99`
/// - C++ signature: `void _0x4F5D183C846CFE99(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "_0x4F5D183C846CFE99")]
#[doc(alias = "N_0x4F5D183C846CFE99")]
#[inline]
pub fn _0x4f5d183c846cfe99(p0: Entity, p1: i32, p2: i32, p3: i32) {
    invoke(0x4F5D183C846CFE99, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::_0x4F69C0F97CCD0A35` — Native ID `0x4F69C0F97CCD0A35` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4F69C0F97CCD0A35`
/// - C++ signature: `BOOL _0x4F69C0F97CCD0A35(Entity p0)`
#[doc(alias = "_0x4F69C0F97CCD0A35")]
#[doc(alias = "N_0x4F69C0F97CCD0A35")]
#[inline]
pub fn _0x4f69c0f97ccd0a35(p0: Entity) -> bool {
    invoke(0x4F69C0F97CCD0A35, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x50A8695BA4DD157D` — Native ID `0x50A8695BA4DD157D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x50A8695BA4DD157D`
/// - C++ signature: `void _0x50A8695BA4DD157D(Entity p0, BOOL p1)`
#[doc(alias = "_0x50A8695BA4DD157D")]
#[doc(alias = "N_0x50A8695BA4DD157D")]
#[inline]
pub fn _0x50a8695ba4dd157d(p0: Entity, p1: bool) {
    invoke(0x50A8695BA4DD157D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x50DA6AD7E0691AF6` — Native ID `0x50DA6AD7E0691AF6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x50DA6AD7E0691AF6`
/// - C++ signature: `void _0x50DA6AD7E0691AF6(Entity p0, BOOL p1)`
#[doc(alias = "_0x50DA6AD7E0691AF6")]
#[doc(alias = "N_0x50DA6AD7E0691AF6")]
#[inline]
pub fn _0x50da6ad7e0691af6(p0: Entity, p1: bool) {
    invoke(0x50DA6AD7E0691AF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x52D51748927C61DD` — Native ID `0x52D51748927C61DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x52D51748927C61DD`
/// - C++ signature: `void _0x52D51748927C61DD(Entity p0)`
#[doc(alias = "_0x52D51748927C61DD")]
#[doc(alias = "N_0x52D51748927C61DD")]
#[inline]
pub fn _0x52d51748927c61dd(p0: Entity) {
    invoke(0x52D51748927C61DD, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x5339989DC27B1523` — Native ID `0x5339989DC27B1523` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5339989DC27B1523`
/// - C++ signature: `Any _0x5339989DC27B1523(int p0)`
#[doc(alias = "_0x5339989DC27B1523")]
#[doc(alias = "N_0x5339989DC27B1523")]
#[inline]
pub fn _0x5339989dc27b1523(p0: i32) -> Any {
    invoke(0x5339989DC27B1523, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x535078529427C5E3` — Native ID `0x535078529427C5E3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x535078529427C5E3`
/// - C++ signature: `BOOL _0x535078529427C5E3(Any p0)`
#[doc(alias = "_0x535078529427C5E3")]
#[doc(alias = "N_0x535078529427C5E3")]
#[inline]
pub fn _0x535078529427c5e3(p0: Any) -> bool {
    invoke(0x535078529427C5E3, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x53852E42645E00E9` — Native ID `0x53852E42645E00E9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x53852E42645E00E9`
/// - C++ signature: `BOOL _0x53852E42645E00E9(Any p0)`
#[doc(alias = "_0x53852E42645E00E9")]
#[doc(alias = "N_0x53852E42645E00E9")]
#[inline]
pub fn _0x53852e42645e00e9(p0: Any) -> bool {
    invoke(0x53852E42645E00E9, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x545A532061BB3115` — Native ID `0x545A532061BB3115` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x545A532061BB3115`
/// - C++ signature: `void _0x545A532061BB3115(Entity p0, float p1)`
#[doc(alias = "_0x545A532061BB3115")]
#[doc(alias = "N_0x545A532061BB3115")]
#[inline]
pub fn _0x545a532061bb3115(p0: Entity, p1: f32) {
    invoke(0x545A532061BB3115, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x5500241FDEFFE663` — Native ID `0x5500241FDEFFE663` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5500241FDEFFE663`
/// - C++ signature: `void _0x5500241FDEFFE663(float p0)`
#[doc(alias = "_0x5500241FDEFFE663")]
#[doc(alias = "N_0x5500241FDEFFE663")]
#[inline]
pub fn _0x5500241fdeffe663(p0: f32) {
    invoke(0x5500241FDEFFE663, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x5575CDEB38C8B5A0` — Native ID `0x5575CDEB38C8B5A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5575CDEB38C8B5A0`
/// - C++ signature: `void _0x5575CDEB38C8B5A0(Entity p0, float p1)`
#[doc(alias = "_0x5575CDEB38C8B5A0")]
#[doc(alias = "N_0x5575CDEB38C8B5A0")]
#[inline]
pub fn _0x5575cdeb38c8b5a0(p0: Entity, p1: f32) {
    invoke(0x5575CDEB38C8B5A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x5860304CCB943C5F` — Native ID `0x5860304CCB943C5F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5860304CCB943C5F`
/// - C++ signature: `void _0x5860304CCB943C5F(Any p0)`
#[doc(alias = "_0x5860304CCB943C5F")]
#[doc(alias = "N_0x5860304CCB943C5F")]
#[inline]
pub fn _0x5860304ccb943c5f(p0: Any) {
    invoke(0x5860304CCB943C5F, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x587DBD5A922CB14D` — Native ID `0x587DBD5A922CB14D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x587DBD5A922CB14D`
/// - C++ signature: `void _0x587DBD5A922CB14D(Entity p0, BOOL p1)`
#[doc(alias = "_0x587DBD5A922CB14D")]
#[doc(alias = "N_0x587DBD5A922CB14D")]
#[inline]
pub fn _0x587dbd5a922cb14d(p0: Entity, p1: bool) {
    invoke(0x587DBD5A922CB14D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x5B8FBCE89C08F648` — Native ID `0x5B8FBCE89C08F648` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5B8FBCE89C08F648`
/// - C++ signature: `void _0x5B8FBCE89C08F648(Entity p0, BOOL p1)`
#[doc(alias = "_0x5B8FBCE89C08F648")]
#[doc(alias = "N_0x5B8FBCE89C08F648")]
#[inline]
pub fn _0x5b8fbce89c08f648(p0: Entity, p1: bool) {
    invoke(0x5B8FBCE89C08F648, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x5FC35E2C773B430B` — Native ID `0x5FC35E2C773B430B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5FC35E2C773B430B`
/// - C++ signature: `void _0x5FC35E2C773B430B(Entity p0, Entity p1)`
#[doc(alias = "_0x5FC35E2C773B430B")]
#[doc(alias = "N_0x5FC35E2C773B430B")]
#[inline]
pub fn _0x5fc35e2c773b430b(p0: Entity, p1: Entity) {
    invoke(0x5FC35E2C773B430B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x6241EB3F464A92E9` — Native ID `0x6241EB3F464A92E9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6241EB3F464A92E9`
/// - C++ signature: `BOOL _0x6241EB3F464A92E9(Any p0)`
#[doc(alias = "_0x6241EB3F464A92E9")]
#[doc(alias = "N_0x6241EB3F464A92E9")]
#[inline]
pub fn _0x6241eb3f464a92e9(p0: Any) -> bool {
    invoke(0x6241EB3F464A92E9, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x62DC67671EB57C32` — Native ID `0x62DC67671EB57C32` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x62DC67671EB57C32`
/// - C++ signature: `void _0x62DC67671EB57C32(Entity p0, BOOL p1)`
#[doc(alias = "_0x62DC67671EB57C32")]
#[doc(alias = "N_0x62DC67671EB57C32")]
#[inline]
pub fn _0x62dc67671eb57c32(p0: Entity, p1: bool) {
    invoke(0x62DC67671EB57C32, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x644FAD83099BCA80` — Native ID `0x644FAD83099BCA80` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x644FAD83099BCA80`
/// - C++ signature: `void _0x644FAD83099BCA80(Entity p0, BOOL p1)`
#[doc(alias = "_0x644FAD83099BCA80")]
#[doc(alias = "N_0x644FAD83099BCA80")]
#[inline]
pub fn _0x644fad83099bca80(p0: Entity, p1: bool) {
    invoke(0x644FAD83099BCA80, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x656F4E4D7BF52DB0` — Native ID `0x656F4E4D7BF52DB0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x656F4E4D7BF52DB0`
/// - C++ signature: `void _0x656F4E4D7BF52DB0(Entity p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x656F4E4D7BF52DB0")]
#[doc(alias = "N_0x656F4E4D7BF52DB0")]
#[inline]
pub fn _0x656f4e4d7bf52db0(p0: Entity, p1: bool, p2: bool, p3: bool) {
    invoke(0x656F4E4D7BF52DB0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::_0x664FF060F67AC7ED` — Native ID `0x664FF060F67AC7ED` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x664FF060F67AC7ED`
/// - C++ signature: `void _0x664FF060F67AC7ED(int p0, int p1, int p2)`
#[doc(alias = "_0x664FF060F67AC7ED")]
#[doc(alias = "N_0x664FF060F67AC7ED")]
#[inline]
pub fn _0x664ff060f67ac7ed(p0: i32, p1: i32, p2: i32) {
    invoke(0x664FF060F67AC7ED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x67096786675FFCB9` — Native ID `0x67096786675FFCB9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67096786675FFCB9`
/// - C++ signature: `void _0x67096786675FFCB9(Entity p0, float p1)`
#[doc(alias = "_0x67096786675FFCB9")]
#[doc(alias = "N_0x67096786675FFCB9")]
#[inline]
pub fn _0x67096786675ffcb9(p0: Entity, p1: f32) {
    invoke(0x67096786675FFCB9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x6740619AD7787698` — Native ID `0x6740619AD7787698` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6740619AD7787698`
/// - C++ signature: `BOOL _0x6740619AD7787698(Entity p0)`
#[doc(alias = "_0x6740619AD7787698")]
#[doc(alias = "N_0x6740619AD7787698")]
#[inline]
pub fn _0x6740619ad7787698(p0: Entity) -> bool {
    invoke(0x6740619AD7787698, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x67DBA2EBEC606795` — Native ID `0x67DBA2EBEC606795` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67DBA2EBEC606795`
/// - C++ signature: `float _0x67DBA2EBEC606795(Entity p0)`
#[doc(alias = "_0x67DBA2EBEC606795")]
#[doc(alias = "N_0x67DBA2EBEC606795")]
#[inline]
pub fn _0x67dba2ebec606795(p0: Entity) -> f32 {
    invoke(0x67DBA2EBEC606795, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x68495DFA15517D68` — Native ID `0x68495DFA15517D68` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x68495DFA15517D68`
/// - C++ signature: `BOOL _0x68495DFA15517D68(Any p0, int p1)`
#[doc(alias = "_0x68495DFA15517D68")]
#[doc(alias = "N_0x68495DFA15517D68")]
#[inline]
pub fn _0x68495dfa15517d68(p0: Any, p1: i32) -> bool {
    invoke(0x68495DFA15517D68, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x698DDFF64BCF35EE` — Native ID `0x698DDFF64BCF35EE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x698DDFF64BCF35EE`
/// - C++ signature: `BOOL _0x698DDFF64BCF35EE(Entity p0)`
#[doc(alias = "_0x698DDFF64BCF35EE")]
#[doc(alias = "N_0x698DDFF64BCF35EE")]
#[inline]
pub fn _0x698ddff64bcf35ee(p0: Entity) -> bool {
    invoke(0x698DDFF64BCF35EE, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x6A27F4C73C40C1A5` — Native ID `0x6A27F4C73C40C1A5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A27F4C73C40C1A5`
/// - C++ signature: `void _0x6A27F4C73C40C1A5(Entity p0, Vector3 p1)`
#[doc(alias = "_0x6A27F4C73C40C1A5")]
#[doc(alias = "N_0x6A27F4C73C40C1A5")]
#[inline]
pub fn _0x6a27f4c73c40c1a5(p0: Entity, p1: Vector3) {
    invoke(0x6A27F4C73C40C1A5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x6B5AE56CDDA2D72A` — Native ID `0x6B5AE56CDDA2D72A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6B5AE56CDDA2D72A`
/// - C++ signature: `void _0x6B5AE56CDDA2D72A(Entity p0, float p1)`
#[doc(alias = "_0x6B5AE56CDDA2D72A")]
#[doc(alias = "N_0x6B5AE56CDDA2D72A")]
#[inline]
pub fn _0x6b5ae56cdda2d72a(p0: Entity, p1: f32) {
    invoke(0x6B5AE56CDDA2D72A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x6B7AB5B6B0A7B729` — Native ID `0x6B7AB5B6B0A7B729` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6B7AB5B6B0A7B729`
/// - C++ signature: `void _0x6B7AB5B6B0A7B729(Entity p0, Hash p1, Hash p2)`
#[doc(alias = "_0x6B7AB5B6B0A7B729")]
#[doc(alias = "N_0x6B7AB5B6B0A7B729")]
#[inline]
pub fn _0x6b7ab5b6b0a7b729(p0: Entity, p1: Hash, p2: Hash) {
    invoke(0x6B7AB5B6B0A7B729, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x6CD4873A6CEDFAC5` — Native ID `0x6CD4873A6CEDFAC5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6CD4873A6CEDFAC5`
/// - C++ signature: `BOOL _0x6CD4873A6CEDFAC5(Entity p0)`
#[doc(alias = "_0x6CD4873A6CEDFAC5")]
#[doc(alias = "N_0x6CD4873A6CEDFAC5")]
#[inline]
pub fn _0x6cd4873a6cedfac5(p0: Entity) -> bool {
    invoke(0x6CD4873A6CEDFAC5, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x71BAF6DA5F71A88F` — Native ID `0x71BAF6DA5F71A88F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x71BAF6DA5F71A88F`
/// - C++ signature: `BOOL _0x71BAF6DA5F71A88F(Any p0, Any p1, Any p2)`
#[doc(alias = "_0x71BAF6DA5F71A88F")]
#[doc(alias = "N_0x71BAF6DA5F71A88F")]
#[inline]
pub fn _0x71baf6da5f71a88f(p0: Any, p1: Any, p2: Any) -> bool {
    invoke(0x71BAF6DA5F71A88F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x72108D977846C5D0` — Native ID `0x72108D977846C5D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x72108D977846C5D0`
/// - C++ signature: `BOOL _0x72108D977846C5D0(Entity p0, BOOL p1)`
#[doc(alias = "_0x72108D977846C5D0")]
#[doc(alias = "N_0x72108D977846C5D0")]
#[inline]
pub fn _0x72108d977846c5d0(p0: Entity, p1: bool) -> bool {
    invoke(0x72108D977846C5D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x7279FD16F3057A70` — Native ID `0x7279FD16F3057A70` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7279FD16F3057A70`
/// - C++ signature: `Hash _0x7279FD16F3057A70(Any p0)`
#[doc(alias = "_0x7279FD16F3057A70")]
#[doc(alias = "N_0x7279FD16F3057A70")]
#[inline]
pub fn _0x7279fd16f3057a70(p0: Any) -> Hash {
    invoke(0x7279FD16F3057A70, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x72BB4D8B509D51E6` — Native ID `0x72BB4D8B509D51E6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x72BB4D8B509D51E6`
/// - C++ signature: `void _0x72BB4D8B509D51E6(int p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x72BB4D8B509D51E6")]
#[doc(alias = "N_0x72BB4D8B509D51E6")]
#[inline]
pub fn _0x72bb4d8b509d51e6(p0: i32, p1: bool, p2: bool, p3: bool) {
    invoke(0x72BB4D8B509D51E6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::_0x73406ED11F4030B6` — Native ID `0x73406ED11F4030B6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x73406ED11F4030B6`
/// - C++ signature: `void _0x73406ED11F4030B6(Entity p0, float p1)`
#[doc(alias = "_0x73406ED11F4030B6")]
#[doc(alias = "N_0x73406ED11F4030B6")]
#[inline]
pub fn _0x73406ed11f4030b6(p0: Entity, p1: f32) {
    invoke(0x73406ED11F4030B6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x745232A5EAF4CDBF` — Native ID `0x745232A5EAF4CDBF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x745232A5EAF4CDBF`
/// - C++ signature: `Any _0x745232A5EAF4CDBF(int p0)`
#[doc(alias = "_0x745232A5EAF4CDBF")]
#[doc(alias = "N_0x745232A5EAF4CDBF")]
#[inline]
pub fn _0x745232a5eaf4cdbf(p0: i32) -> Any {
    invoke(0x745232A5EAF4CDBF, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x7467DC6EF5A16C74` — Native ID `0x7467DC6EF5A16C74` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7467DC6EF5A16C74`
/// - C++ signature: `void _0x7467DC6EF5A16C74(Entity p0, BOOL p1)`
#[doc(alias = "_0x7467DC6EF5A16C74")]
#[doc(alias = "N_0x7467DC6EF5A16C74")]
#[inline]
pub fn _0x7467dc6ef5a16c74(p0: Entity, p1: bool) {
    invoke(0x7467DC6EF5A16C74, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x75184D8663916D1F` — Native ID `0x75184D8663916D1F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x75184D8663916D1F`
/// - C++ signature: `BOOL _0x75184D8663916D1F(Entity p0)`
#[doc(alias = "_0x75184D8663916D1F")]
#[doc(alias = "N_0x75184D8663916D1F")]
#[inline]
pub fn _0x75184d8663916d1f(p0: Entity) -> bool {
    invoke(0x75184D8663916D1F, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x76FFD428E41FDC9E` — Native ID `0x76FFD428E41FDC9E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x76FFD428E41FDC9E`
/// - C++ signature: `void _0x76FFD428E41FDC9E(int p0, BOOL p1)`
#[doc(alias = "_0x76FFD428E41FDC9E")]
#[doc(alias = "N_0x76FFD428E41FDC9E")]
#[inline]
pub fn _0x76ffd428e41fdc9e(p0: i32, p1: bool) {
    invoke(0x76FFD428E41FDC9E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x778A1EDA835E6355` — Native ID `0x778A1EDA835E6355` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x778A1EDA835E6355`
/// - C++ signature: `void _0x778A1EDA835E6355(Entity p0, BOOL p1)`
#[doc(alias = "_0x778A1EDA835E6355")]
#[doc(alias = "N_0x778A1EDA835E6355")]
#[inline]
pub fn _0x778a1eda835e6355(p0: Entity, p1: bool) {
    invoke(0x778A1EDA835E6355, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x79C3A6DD968D5E7B` — Native ID `0x79C3A6DD968D5E7B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x79C3A6DD968D5E7B`
/// - C++ signature: `void _0x79C3A6DD968D5E7B(Entity p0, BOOL p1)`
#[doc(alias = "_0x79C3A6DD968D5E7B")]
#[doc(alias = "N_0x79C3A6DD968D5E7B")]
#[inline]
pub fn _0x79c3a6dd968d5e7b(p0: Entity, p1: bool) {
    invoke(0x79C3A6DD968D5E7B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x7A846B2858D4E40C` — Native ID `0x7A846B2858D4E40C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7A846B2858D4E40C`
/// - C++ signature: `void _0x7A846B2858D4E40C(Entity p0, BOOL p1)`
#[doc(alias = "_0x7A846B2858D4E40C")]
#[doc(alias = "N_0x7A846B2858D4E40C")]
#[inline]
pub fn _0x7a846b2858d4e40c(p0: Entity, p1: bool) {
    invoke(0x7A846B2858D4E40C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x7B709051A1569264` — Native ID `0x7B709051A1569264` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7B709051A1569264`
/// - C++ signature: `BOOL _0x7B709051A1569264(Entity p0)`
#[doc(alias = "_0x7B709051A1569264")]
#[doc(alias = "N_0x7B709051A1569264")]
#[inline]
pub fn _0x7b709051a1569264(p0: Entity) -> bool {
    invoke(0x7B709051A1569264, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x7B82813A5F4CB43F` — Native ID `0x7B82813A5F4CB43F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7B82813A5F4CB43F`
/// - C++ signature: `void _0x7B82813A5F4CB43F(Entity p0, BOOL p1)`
#[doc(alias = "_0x7B82813A5F4CB43F")]
#[doc(alias = "N_0x7B82813A5F4CB43F")]
#[inline]
pub fn _0x7b82813a5f4cb43f(p0: Entity, p1: bool) {
    invoke(0x7B82813A5F4CB43F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x7DC679BC88D6D0F1` — Native ID `0x7DC679BC88D6D0F1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7DC679BC88D6D0F1`
/// - C++ signature: `void _0x7DC679BC88D6D0F1(Entity p0, BOOL p1)`
#[doc(alias = "_0x7DC679BC88D6D0F1")]
#[doc(alias = "N_0x7DC679BC88D6D0F1")]
#[inline]
pub fn _0x7dc679bc88d6d0f1(p0: Entity, p1: bool) {
    invoke(0x7DC679BC88D6D0F1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x80FEFC7717285E68` — Native ID `0x80FEFC7717285E68` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x80FEFC7717285E68`
/// - C++ signature: `Vector3 _0x80FEFC7717285E68(Entity p0)`
#[doc(alias = "_0x80FEFC7717285E68")]
#[doc(alias = "N_0x80FEFC7717285E68")]
#[inline]
pub fn _0x80fefc7717285e68(p0: Entity) -> Vector3 {
    invoke(0x80FEFC7717285E68, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x81289C2011ED8A5D` — Native ID `0x81289C2011ED8A5D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x81289C2011ED8A5D`
/// - C++ signature: `Entity _0x81289C2011ED8A5D(Entity p0, BOOL p1)`
#[doc(alias = "_0x81289C2011ED8A5D")]
#[doc(alias = "N_0x81289C2011ED8A5D")]
#[inline]
pub fn _0x81289c2011ed8a5d(p0: Entity, p1: bool) -> Entity {
    invoke(0x81289C2011ED8A5D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x815106AA134B48C1` — Native ID `0x815106AA134B48C1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x815106AA134B48C1`
/// - C++ signature: `void _0x815106AA134B48C1(Entity p0, BOOL p1)`
#[doc(alias = "_0x815106AA134B48C1")]
#[doc(alias = "N_0x815106AA134B48C1")]
#[inline]
pub fn _0x815106aa134b48c1(p0: Entity, p1: bool) {
    invoke(0x815106AA134B48C1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x82C5FC3BCF4C3D2F` — Native ID `0x82C5FC3BCF4C3D2F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x82C5FC3BCF4C3D2F`
/// - C++ signature: `void _0x82C5FC3BCF4C3D2F(int p0, BOOL p1)`
#[doc(alias = "_0x82C5FC3BCF4C3D2F")]
#[doc(alias = "N_0x82C5FC3BCF4C3D2F")]
#[inline]
pub fn _0x82c5fc3bcf4c3d2f(p0: i32, p1: bool) {
    invoke(0x82C5FC3BCF4C3D2F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x8534B36C6846E0EF` — Native ID `0x8534B36C6846E0EF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8534B36C6846E0EF`
/// - C++ signature: `BOOL _0x8534B36C6846E0EF(int p0, int p1)`
#[doc(alias = "_0x8534B36C6846E0EF")]
#[doc(alias = "N_0x8534B36C6846E0EF")]
#[inline]
pub fn _0x8534b36c6846e0ef(p0: i32, p1: i32) -> bool {
    invoke(0x8534B36C6846E0EF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x8604DA1A956F997C` — Native ID `0x8604DA1A956F997C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8604DA1A956F997C`
/// - C++ signature: `void _0x8604DA1A956F997C(Entity p0, BOOL p1)`
#[doc(alias = "_0x8604DA1A956F997C")]
#[doc(alias = "N_0x8604DA1A956F997C")]
#[inline]
pub fn _0x8604da1a956f997c(p0: Entity, p1: bool) {
    invoke(0x8604DA1A956F997C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x8753EB13DE77F4FC` — Native ID `0x8753EB13DE77F4FC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8753EB13DE77F4FC`
/// - C++ signature: `BOOL _0x8753EB13DE77F4FC(Entity p0)`
#[doc(alias = "_0x8753EB13DE77F4FC")]
#[doc(alias = "N_0x8753EB13DE77F4FC")]
#[inline]
pub fn _0x8753eb13de77f4fc(p0: Entity) -> bool {
    invoke(0x8753EB13DE77F4FC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x88638E3B8C6873BA` — Native ID `0x88638E3B8C6873BA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x88638E3B8C6873BA`
/// - C++ signature: `void _0x88638E3B8C6873BA(Entity p0, BOOL p1)`
#[doc(alias = "_0x88638E3B8C6873BA")]
#[doc(alias = "N_0x88638E3B8C6873BA")]
#[inline]
pub fn _0x88638e3b8c6873ba(p0: Entity, p1: bool) {
    invoke(0x88638E3B8C6873BA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x88EA2F09E464074E` — Native ID `0x88EA2F09E464074E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x88EA2F09E464074E`
/// - C++ signature: `void _0x88EA2F09E464074E(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "_0x88EA2F09E464074E")]
#[doc(alias = "N_0x88EA2F09E464074E")]
#[inline]
pub fn _0x88ea2f09e464074e(p0: Entity, p1: Entity, p2: bool) {
    invoke(0x88EA2F09E464074E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x88F0FDBEF5048BA8` — Native ID `0x88F0FDBEF5048BA8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x88F0FDBEF5048BA8`
/// - C++ signature: `Any _0x88F0FDBEF5048BA8(Entity p0)`
#[doc(alias = "_0x88F0FDBEF5048BA8")]
#[doc(alias = "N_0x88F0FDBEF5048BA8")]
#[inline]
pub fn _0x88f0fdbef5048ba8(p0: Entity) -> Any {
    invoke(0x88F0FDBEF5048BA8, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x8CFC4B146284F076` — Native ID `0x8CFC4B146284F076` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8CFC4B146284F076`
/// - C++ signature: `BOOL _0x8CFC4B146284F076(Entity p0, float p1)`
#[doc(alias = "_0x8CFC4B146284F076")]
#[doc(alias = "N_0x8CFC4B146284F076")]
#[inline]
pub fn _0x8cfc4b146284f076(p0: Entity, p1: f32) -> bool {
    invoke(0x8CFC4B146284F076, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x8E42F445123DFA25` — Native ID `0x8E42F445123DFA25` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8E42F445123DFA25`
/// - C++ signature: `BOOL _0x8E42F445123DFA25(Entity p0, int p1)`
#[doc(alias = "_0x8E42F445123DFA25")]
#[doc(alias = "N_0x8E42F445123DFA25")]
#[inline]
pub fn _0x8e42f445123dfa25(p0: Entity, p1: i32) -> bool {
    invoke(0x8E42F445123DFA25, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x8EA42ED715E314E3` — Native ID `0x8EA42ED715E314E3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8EA42ED715E314E3`
/// - C++ signature: `Hash _0x8EA42ED715E314E3(Any p0)`
#[doc(alias = "_0x8EA42ED715E314E3")]
#[doc(alias = "N_0x8EA42ED715E314E3")]
#[inline]
pub fn _0x8ea42ed715e314e3(p0: Any) -> Hash {
    invoke(0x8EA42ED715E314E3, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x900563B76B45FEF7` — Native ID `0x900563B76B45FEF7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x900563B76B45FEF7`
/// - C++ signature: `void _0x900563B76B45FEF7(Entity p0, float p1)`
#[doc(alias = "_0x900563B76B45FEF7")]
#[doc(alias = "N_0x900563B76B45FEF7")]
#[inline]
pub fn _0x900563b76b45fef7(p0: Entity, p1: f32) {
    invoke(0x900563B76B45FEF7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x90DCE48DDC4A0657` — Native ID `0x90DCE48DDC4A0657` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x90DCE48DDC4A0657`
/// - C++ signature: `void _0x90DCE48DDC4A0657(Entity p0)`
#[doc(alias = "_0x90DCE48DDC4A0657")]
#[doc(alias = "N_0x90DCE48DDC4A0657")]
#[inline]
pub fn _0x90dce48ddc4a0657(p0: Entity) {
    invoke(0x90DCE48DDC4A0657, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x9189233313C710AC` — Native ID `0x9189233313C710AC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9189233313C710AC`
/// - C++ signature: `BOOL _0x9189233313C710AC(Entity p0)`
#[doc(alias = "_0x9189233313C710AC")]
#[doc(alias = "N_0x9189233313C710AC")]
#[inline]
pub fn _0x9189233313c710ac(p0: Entity) -> bool {
    invoke(0x9189233313C710AC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x9226881282A84EA0` — Native ID `0x9226881282A84EA0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9226881282A84EA0`
/// - C++ signature: `Any _0x9226881282A84EA0(Any p0)`
#[doc(alias = "_0x9226881282A84EA0")]
#[doc(alias = "N_0x9226881282A84EA0")]
#[inline]
pub fn _0x9226881282a84ea0(p0: Any) -> Any {
    invoke(0x9226881282A84EA0, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x925CCED065F1D275` — Native ID `0x925CCED065F1D275` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x925CCED065F1D275`
/// - C++ signature: `Any _0x925CCED065F1D275(Any p0)`
#[doc(alias = "_0x925CCED065F1D275")]
#[doc(alias = "N_0x925CCED065F1D275")]
#[inline]
pub fn _0x925cced065f1d275(p0: Any) -> Any {
    invoke(0x925CCED065F1D275, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x92D2F165D48A28BA` — Native ID `0x92D2F165D48A28BA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x92D2F165D48A28BA`
/// - C++ signature: `void _0x92D2F165D48A28BA(Entity p0, BOOL p1)`
#[doc(alias = "_0x92D2F165D48A28BA")]
#[doc(alias = "N_0x92D2F165D48A28BA")]
#[inline]
pub fn _0x92d2f165d48a28ba(p0: Entity, p1: bool) {
    invoke(0x92D2F165D48A28BA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x9399B76927E69743` — Native ID `0x9399B76927E69743` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9399B76927E69743`
/// - C++ signature: `BOOL _0x9399B76927E69743(Entity p0, BOOL p1, Entity p2, Any p3, Any p4)`
#[doc(alias = "_0x9399B76927E69743")]
#[doc(alias = "N_0x9399B76927E69743")]
#[inline]
pub fn _0x9399b76927e69743(p0: Entity, p1: bool, p2: Entity, p3: Any, p4: Any) -> bool {
    invoke(0x9399B76927E69743, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::_0x93B1AD06A957D264` — Native ID `0x93B1AD06A957D264` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x93B1AD06A957D264`
/// - C++ signature: `void _0x93B1AD06A957D264(Entity p0, BOOL p1)`
#[doc(alias = "_0x93B1AD06A957D264")]
#[doc(alias = "N_0x93B1AD06A957D264")]
#[inline]
pub fn _0x93b1ad06a957d264(p0: Entity, p1: bool) {
    invoke(0x93B1AD06A957D264, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x93B934401587D3FF` — Native ID `0x93B934401587D3FF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x93B934401587D3FF`
/// - C++ signature: `void _0x93B934401587D3FF(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x93B934401587D3FF")]
#[doc(alias = "N_0x93B934401587D3FF")]
#[inline]
pub fn _0x93b934401587d3ff(p0: Entity, p1: i32, p2: bool) {
    invoke(0x93B934401587D3FF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x94B68849B4AE98AD` — Native ID `0x94B68849B4AE98AD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x94B68849B4AE98AD`
/// - C++ signature: `void _0x94B68849B4AE98AD(Entity p0, BOOL p1)`
#[doc(alias = "_0x94B68849B4AE98AD")]
#[doc(alias = "N_0x94B68849B4AE98AD")]
#[inline]
pub fn _0x94b68849b4ae98ad(p0: Entity, p1: bool) {
    invoke(0x94B68849B4AE98AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x965BAB901B3D392E` — Native ID `0x965BAB901B3D392E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x965BAB901B3D392E`
/// - C++ signature: `void _0x965BAB901B3D392E(Entity p0, BOOL p1)`
#[doc(alias = "_0x965BAB901B3D392E")]
#[doc(alias = "N_0x965BAB901B3D392E")]
#[inline]
pub fn _0x965bab901b3d392e(p0: Entity, p1: bool) {
    invoke(0x965BAB901B3D392E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x96FB48A4A6113751` — Native ID `0x96FB48A4A6113751` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x96FB48A4A6113751`
/// - C++ signature: `void _0x96FB48A4A6113751(Entity p0, Any p1)`
#[doc(alias = "_0x96FB48A4A6113751")]
#[doc(alias = "N_0x96FB48A4A6113751")]
#[inline]
pub fn _0x96fb48a4a6113751(p0: Entity, p1: Any) {
    invoke(0x96FB48A4A6113751, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x987CB4E695EEC1BF` — Native ID `0x987CB4E695EEC1BF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x987CB4E695EEC1BF`
/// - C++ signature: `Hash _0x987CB4E695EEC1BF(Entity p0)`
#[doc(alias = "_0x987CB4E695EEC1BF")]
#[doc(alias = "N_0x987CB4E695EEC1BF")]
#[inline]
pub fn _0x987cb4e695eec1bf(p0: Entity) -> Hash {
    invoke(0x987CB4E695EEC1BF, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x9A0C5429826FCC3C` — Native ID `0x9A0C5429826FCC3C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9A0C5429826FCC3C`
/// - C++ signature: `BOOL _0x9A0C5429826FCC3C(Entity p0)`
#[doc(alias = "_0x9A0C5429826FCC3C")]
#[doc(alias = "N_0x9A0C5429826FCC3C")]
#[inline]
pub fn _0x9a0c5429826fcc3c(p0: Entity) -> bool {
    invoke(0x9A0C5429826FCC3C, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x9C072E35609D58C4` — Native ID `0x9C072E35609D58C4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9C072E35609D58C4`
/// - C++ signature: `void _0x9C072E35609D58C4(Entity p0, BOOL p1)`
#[doc(alias = "_0x9C072E35609D58C4")]
#[doc(alias = "N_0x9C072E35609D58C4")]
#[inline]
pub fn _0x9c072e35609d58c4(p0: Entity, p1: bool) {
    invoke(0x9C072E35609D58C4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x9C80E5122448EE26` — Native ID `0x9C80E5122448EE26` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9C80E5122448EE26`
/// - C++ signature: `BOOL _0x9C80E5122448EE26(Entity p0)`
#[doc(alias = "_0x9C80E5122448EE26")]
#[doc(alias = "N_0x9C80E5122448EE26")]
#[inline]
pub fn _0x9c80e5122448ee26(p0: Entity) -> bool {
    invoke(0x9C80E5122448EE26, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x9D3825FF88C2ACF0` — Native ID `0x9D3825FF88C2ACF0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9D3825FF88C2ACF0`
/// - C++ signature: `void _0x9D3825FF88C2ACF0(Entity p0, Any p1, Any p2)`
#[doc(alias = "_0x9D3825FF88C2ACF0")]
#[doc(alias = "N_0x9D3825FF88C2ACF0")]
#[inline]
pub fn _0x9d3825ff88c2acf0(p0: Entity, p1: Any, p2: Any) {
    invoke(0x9D3825FF88C2ACF0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x9D56A17DE82BD0C7` — Native ID `0x9D56A17DE82BD0C7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9D56A17DE82BD0C7`
/// - C++ signature: `void _0x9D56A17DE82BD0C7(Entity p0, float p1)`
#[doc(alias = "_0x9D56A17DE82BD0C7")]
#[doc(alias = "N_0x9D56A17DE82BD0C7")]
#[inline]
pub fn _0x9d56a17de82bd0c7(p0: Entity, p1: f32) {
    invoke(0x9D56A17DE82BD0C7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0x9E756C70052AED9B` — Native ID `0x9E756C70052AED9B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9E756C70052AED9B`
/// - C++ signature: `void _0x9E756C70052AED9B(Entity p0, BOOL p1, float p2)`
#[doc(alias = "_0x9E756C70052AED9B")]
#[doc(alias = "N_0x9E756C70052AED9B")]
#[inline]
pub fn _0x9e756c70052aed9b(p0: Entity, p1: bool, p2: f32) {
    invoke(0x9E756C70052AED9B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0x9EBFC4FFDE6EFF9F` — Native ID `0x9EBFC4FFDE6EFF9F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9EBFC4FFDE6EFF9F`
/// - C++ signature: `void _0x9EBFC4FFDE6EFF9F(int p0)`
#[doc(alias = "_0x9EBFC4FFDE6EFF9F")]
#[doc(alias = "N_0x9EBFC4FFDE6EFF9F")]
#[inline]
pub fn _0x9ebfc4ffde6eff9f(p0: i32) {
    invoke(0x9EBFC4FFDE6EFF9F, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0x9FD6C1648663E139` — Native ID `0x9FD6C1648663E139` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9FD6C1648663E139`
/// - C++ signature: `void _0x9FD6C1648663E139(BOOL p0)`
#[doc(alias = "_0x9FD6C1648663E139")]
#[doc(alias = "N_0x9FD6C1648663E139")]
#[inline]
pub fn _0x9fd6c1648663e139(p0: bool) {
    invoke(0x9FD6C1648663E139, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xA10B60B3B7652E54` — Native ID `0xA10B60B3B7652E54` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA10B60B3B7652E54`
/// - C++ signature: `BOOL _0xA10B60B3B7652E54(int p0, Any p1)`
#[doc(alias = "_0xA10B60B3B7652E54")]
#[doc(alias = "N_0xA10B60B3B7652E54")]
#[inline]
pub fn _0xa10b60b3b7652e54(p0: i32, p1: Any) -> bool {
    invoke(0xA10B60B3B7652E54, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xA1F1DEE0AEDBD5CF` — Native ID `0xA1F1DEE0AEDBD5CF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA1F1DEE0AEDBD5CF`
/// - C++ signature: `void _0xA1F1DEE0AEDBD5CF(Entity p0, float p1)`
#[doc(alias = "_0xA1F1DEE0AEDBD5CF")]
#[doc(alias = "N_0xA1F1DEE0AEDBD5CF")]
#[inline]
pub fn _0xa1f1dee0aedbd5cf(p0: Entity, p1: f32) {
    invoke(0xA1F1DEE0AEDBD5CF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xA2E21E7BB392A436` — Native ID `0xA2E21E7BB392A436` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA2E21E7BB392A436`
/// - C++ signature: `BOOL _0xA2E21E7BB392A436(int p0)`
#[doc(alias = "_0xA2E21E7BB392A436")]
#[doc(alias = "N_0xA2E21E7BB392A436")]
#[inline]
pub fn _0xa2e21e7bb392a436(p0: i32) -> bool {
    invoke(0xA2E21E7BB392A436, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xA44FA5AF6C1D21B8` — Native ID `0xA44FA5AF6C1D21B8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA44FA5AF6C1D21B8`
/// - C++ signature: `void _0xA44FA5AF6C1D21B8(Entity p0, float p1)`
#[doc(alias = "_0xA44FA5AF6C1D21B8")]
#[doc(alias = "N_0xA44FA5AF6C1D21B8")]
#[inline]
pub fn _0xa44fa5af6c1d21b8(p0: Entity, p1: f32) {
    invoke(0xA44FA5AF6C1D21B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xA6EC0A6FABFA920B` — Native ID `0xA6EC0A6FABFA920B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA6EC0A6FABFA920B`
/// - C++ signature: `void _0xA6EC0A6FABFA920B(Entity p0, BOOL p1)`
#[doc(alias = "_0xA6EC0A6FABFA920B")]
#[doc(alias = "N_0xA6EC0A6FABFA920B")]
#[inline]
pub fn _0xa6ec0a6fabfa920b(p0: Entity, p1: bool) {
    invoke(0xA6EC0A6FABFA920B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xA6F550B006AEC831` — Native ID `0xA6F550B006AEC831` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA6F550B006AEC831`
/// - C++ signature: `BOOL _0xA6F550B006AEC831(Entity p0)`
#[doc(alias = "_0xA6F550B006AEC831")]
#[doc(alias = "N_0xA6F550B006AEC831")]
#[inline]
pub fn _0xa6f550b006aec831(p0: Entity) -> bool {
    invoke(0xA6F550B006AEC831, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xA7EA74E43F9AD851` — Native ID `0xA7EA74E43F9AD851` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA7EA74E43F9AD851`
/// - C++ signature: `void _0xA7EA74E43F9AD851(Entity p0, int p1, Hash p2, Vector3 p3, BOOL p4, BOOL p5, BOOL p6)`
#[doc(alias = "_0xA7EA74E43F9AD851")]
#[doc(alias = "N_0xA7EA74E43F9AD851")]
#[inline]
pub fn _0xa7ea74e43f9ad851(p0: Entity, p1: i32, p2: Hash, p3: Vector3, p4: bool, p5: bool, p6: bool) {
    invoke(0xA7EA74E43F9AD851, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `VEHICLE::_0xA8021EF79500BB16` — Native ID `0xA8021EF79500BB16` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA8021EF79500BB16`
/// - C++ signature: `void _0xA8021EF79500BB16(Entity p0, BOOL p1)`
#[doc(alias = "_0xA8021EF79500BB16")]
#[doc(alias = "N_0xA8021EF79500BB16")]
#[inline]
pub fn _0xa8021ef79500bb16(p0: Entity, p1: bool) {
    invoke(0xA8021EF79500BB16, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xA81D93C14400F82A` — Native ID `0xA81D93C14400F82A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA81D93C14400F82A`
/// - C++ signature: `Hash _0xA81D93C14400F82A(int p0)`
#[doc(alias = "_0xA81D93C14400F82A")]
#[doc(alias = "N_0xA81D93C14400F82A")]
#[inline]
pub fn _0xa81d93c14400f82a(p0: i32) -> Hash {
    invoke(0xA81D93C14400F82A, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xA8495F4E84092CC4` — Native ID `0xA8495F4E84092CC4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA8495F4E84092CC4`
/// - C++ signature: `void _0xA8495F4E84092CC4(Entity p0, float p1)`
#[doc(alias = "_0xA8495F4E84092CC4")]
#[doc(alias = "N_0xA8495F4E84092CC4")]
#[inline]
pub fn _0xa8495f4e84092cc4(p0: Entity, p1: f32) {
    invoke(0xA8495F4E84092CC4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xAC7E989CA0303B7A` — Native ID `0xAC7E989CA0303B7A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAC7E989CA0303B7A`
/// - C++ signature: `int _0xAC7E989CA0303B7A(int p0)`
#[doc(alias = "_0xAC7E989CA0303B7A")]
#[doc(alias = "N_0xAC7E989CA0303B7A")]
#[inline]
pub fn _0xac7e989ca0303b7a(p0: i32) -> i32 {
    invoke(0xAC7E989CA0303B7A, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xAD1695F626AD9EE8` — Native ID `0xAD1695F626AD9EE8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAD1695F626AD9EE8`
/// - C++ signature: `void _0xAD1695F626AD9EE8(Entity p0, int p1, int p2)`
#[doc(alias = "_0xAD1695F626AD9EE8")]
#[doc(alias = "N_0xAD1695F626AD9EE8")]
#[inline]
pub fn _0xad1695f626ad9ee8(p0: Entity, p1: i32, p2: i32) {
    invoke(0xAD1695F626AD9EE8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xADDC96400AE6FA7A` — Native ID `0xADDC96400AE6FA7A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xADDC96400AE6FA7A`
/// - C++ signature: `BOOL _0xADDC96400AE6FA7A(int p0, Hash p1)`
#[doc(alias = "_0xADDC96400AE6FA7A")]
#[doc(alias = "N_0xADDC96400AE6FA7A")]
#[inline]
pub fn _0xaddc96400ae6fa7a(p0: i32, p1: Hash) -> bool {
    invoke(0xADDC96400AE6FA7A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xB242861C8F623782` — Native ID `0xB242861C8F623782` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB242861C8F623782`
/// - C++ signature: `BOOL _0xB242861C8F623782(Entity p0, Any p1)`
#[doc(alias = "_0xB242861C8F623782")]
#[doc(alias = "N_0xB242861C8F623782")]
#[inline]
pub fn _0xb242861c8f623782(p0: Entity, p1: Any) -> bool {
    invoke(0xB242861C8F623782, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xB355AA74DF65D1B5` — Native ID `0xB355AA74DF65D1B5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB355AA74DF65D1B5`
/// - C++ signature: `void _0xB355AA74DF65D1B5(Entity p0, Any p1, Any p2)`
#[doc(alias = "_0xB355AA74DF65D1B5")]
#[doc(alias = "N_0xB355AA74DF65D1B5")]
#[inline]
pub fn _0xb355aa74df65d1b5(p0: Entity, p1: Any, p2: Any) {
    invoke(0xB355AA74DF65D1B5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xB45E11C68DBF9030` — Native ID `0xB45E11C68DBF9030` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB45E11C68DBF9030`
/// - C++ signature: `void _0xB45E11C68DBF9030(Entity p0, BOOL p1)`
#[doc(alias = "_0xB45E11C68DBF9030")]
#[doc(alias = "N_0xB45E11C68DBF9030")]
#[inline]
pub fn _0xb45e11c68dbf9030(p0: Entity, p1: bool) {
    invoke(0xB45E11C68DBF9030, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xB4856771BA4C94BC` — Native ID `0xB4856771BA4C94BC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB4856771BA4C94BC`
/// - C++ signature: `void _0xB4856771BA4C94BC(int p0, BOOL p1)`
#[doc(alias = "_0xB4856771BA4C94BC")]
#[doc(alias = "N_0xB4856771BA4C94BC")]
#[inline]
pub fn _0xb4856771ba4c94bc(p0: i32, p1: bool) {
    invoke(0xB4856771BA4C94BC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xB5F440FBEDEBC47E` — Native ID `0xB5F440FBEDEBC47E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB5F440FBEDEBC47E`
/// - C++ signature: `int _0xB5F440FBEDEBC47E(int p0)`
#[doc(alias = "_0xB5F440FBEDEBC47E")]
#[doc(alias = "N_0xB5F440FBEDEBC47E")]
#[inline]
pub fn _0xb5f440fbedebc47e(p0: i32) -> i32 {
    invoke(0xB5F440FBEDEBC47E, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xB64AF11F02C23FA3` — Native ID `0xB64AF11F02C23FA3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB64AF11F02C23FA3`
/// - C++ signature: `Hash _0xB64AF11F02C23FA3(Entity p0)`
#[doc(alias = "_0xB64AF11F02C23FA3")]
#[doc(alias = "N_0xB64AF11F02C23FA3")]
#[inline]
pub fn _0xb64af11f02c23fa3(p0: Entity) -> Hash {
    invoke(0xB64AF11F02C23FA3, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xB720A727ED600671` — Native ID `0xB720A727ED600671` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB720A727ED600671`
/// - C++ signature: `void _0xB720A727ED600671(int p0, int p1)`
#[doc(alias = "_0xB720A727ED600671")]
#[doc(alias = "N_0xB720A727ED600671")]
#[inline]
pub fn _0xb720a727ed600671(p0: i32, p1: i32) {
    invoke(0xB720A727ED600671, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xB7820AED37E20D40` — Native ID `0xB7820AED37E20D40` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB7820AED37E20D40`
/// - C++ signature: `void _0xB7820AED37E20D40(Entity p0, BOOL p1)`
#[doc(alias = "_0xB7820AED37E20D40")]
#[doc(alias = "N_0xB7820AED37E20D40")]
#[inline]
pub fn _0xb7820aed37e20d40(p0: Entity, p1: bool) {
    invoke(0xB7820AED37E20D40, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xB9874E62FB539C94` — Native ID `0xB9874E62FB539C94` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB9874E62FB539C94`
/// - C++ signature: `BOOL _0xB9874E62FB539C94(Any p0)`
#[doc(alias = "_0xB9874E62FB539C94")]
#[doc(alias = "N_0xB9874E62FB539C94")]
#[inline]
pub fn _0xb9874e62fb539c94(p0: Any) -> bool {
    invoke(0xB9874E62FB539C94, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xB9A1D69F41F0839E` — Native ID `0xB9A1D69F41F0839E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB9A1D69F41F0839E`
/// - C++ signature: `Hash _0xB9A1D69F41F0839E(Entity p0)`
#[doc(alias = "_0xB9A1D69F41F0839E")]
#[doc(alias = "N_0xB9A1D69F41F0839E")]
#[inline]
pub fn _0xb9a1d69f41f0839e(p0: Entity) -> Hash {
    invoke(0xB9A1D69F41F0839E, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xBA26F0546829725B` — Native ID `0xBA26F0546829725B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBA26F0546829725B`
/// - C++ signature: `BOOL _0xBA26F0546829725B(Entity p0)`
#[doc(alias = "_0xBA26F0546829725B")]
#[doc(alias = "N_0xBA26F0546829725B")]
#[inline]
pub fn _0xba26f0546829725b(p0: Entity) -> bool {
    invoke(0xBA26F0546829725B, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xBC58A442E1F84703` — Native ID `0xBC58A442E1F84703` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBC58A442E1F84703`
/// - C++ signature: `void _0xBC58A442E1F84703(Entity p0, BOOL p1)`
#[doc(alias = "_0xBC58A442E1F84703")]
#[doc(alias = "N_0xBC58A442E1F84703")]
#[inline]
pub fn _0xbc58a442e1f84703(p0: Entity, p1: bool) {
    invoke(0xBC58A442E1F84703, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xBD1954EDD1219FC6` — Native ID `0xBD1954EDD1219FC6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBD1954EDD1219FC6`
/// - C++ signature: `void _0xBD1954EDD1219FC6(Entity p0, BOOL p1)`
#[doc(alias = "_0xBD1954EDD1219FC6")]
#[doc(alias = "N_0xBD1954EDD1219FC6")]
#[inline]
pub fn _0xbd1954edd1219fc6(p0: Entity, p1: bool) {
    invoke(0xBD1954EDD1219FC6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xBF127666B81CD656` — Native ID `0xBF127666B81CD656` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF127666B81CD656`
/// - C++ signature: `void _0xBF127666B81CD656(Entity p0, int p1, int p2, int p3, int p4)`
#[doc(alias = "_0xBF127666B81CD656")]
#[doc(alias = "N_0xBF127666B81CD656")]
#[inline]
pub fn _0xbf127666b81cd656(p0: Entity, p1: i32, p2: i32, p3: i32, p4: i32) {
    invoke(0xBF127666B81CD656, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::_0xBF8DB1700AE93DC1` — Native ID `0xBF8DB1700AE93DC1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF8DB1700AE93DC1`
/// - C++ signature: `void _0xBF8DB1700AE93DC1(Entity p0, BOOL p1)`
#[doc(alias = "_0xBF8DB1700AE93DC1")]
#[doc(alias = "N_0xBF8DB1700AE93DC1")]
#[inline]
pub fn _0xbf8db1700ae93dc1(p0: Entity, p1: bool) {
    invoke(0xBF8DB1700AE93DC1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xC08ADF8833F50C7F` — Native ID `0xC08ADF8833F50C7F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC08ADF8833F50C7F`
/// - C++ signature: `BOOL _0xC08ADF8833F50C7F(int p0, int p1, Any p2)`
#[doc(alias = "_0xC08ADF8833F50C7F")]
#[doc(alias = "N_0xC08ADF8833F50C7F")]
#[inline]
pub fn _0xc08adf8833f50c7f(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xC08ADF8833F50C7F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xC25D404CF77FA2CD` — Native ID `0xC25D404CF77FA2CD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC25D404CF77FA2CD`
/// - C++ signature: `Hash _0xC25D404CF77FA2CD(Any p0)`
#[doc(alias = "_0xC25D404CF77FA2CD")]
#[doc(alias = "N_0xC25D404CF77FA2CD")]
#[inline]
pub fn _0xc25d404cf77fa2cd(p0: Any) -> Hash {
    invoke(0xC25D404CF77FA2CD, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xC29302BCC12E9057` — Native ID `0xC29302BCC12E9057` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC29302BCC12E9057`
/// - C++ signature: `void _0xC29302BCC12E9057(Entity p0, BOOL p1)`
#[doc(alias = "_0xC29302BCC12E9057")]
#[doc(alias = "N_0xC29302BCC12E9057")]
#[inline]
pub fn _0xc29302bcc12e9057(p0: Entity, p1: bool) {
    invoke(0xC29302BCC12E9057, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xC427798F0A4DD78D` — Native ID `0xC427798F0A4DD78D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC427798F0A4DD78D`
/// - C++ signature: `BOOL _0xC427798F0A4DD78D(Entity p0)`
#[doc(alias = "_0xC427798F0A4DD78D")]
#[doc(alias = "N_0xC427798F0A4DD78D")]
#[inline]
pub fn _0xc427798f0a4dd78d(p0: Entity) -> bool {
    invoke(0xC427798F0A4DD78D, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xC4988093EB9C438F` — Native ID `0xC4988093EB9C438F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC4988093EB9C438F`
/// - C++ signature: `void _0xC4988093EB9C438F(Entity p0, int p1)`
#[doc(alias = "_0xC4988093EB9C438F")]
#[doc(alias = "N_0xC4988093EB9C438F")]
#[inline]
pub fn _0xc4988093eb9c438f(p0: Entity, p1: i32) {
    invoke(0xC4988093EB9C438F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xC5FDA9F7CD48D9FF` — Native ID `0xC5FDA9F7CD48D9FF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC5FDA9F7CD48D9FF`
/// - C++ signature: `int _0xC5FDA9F7CD48D9FF(Entity p0)`
#[doc(alias = "_0xC5FDA9F7CD48D9FF")]
#[doc(alias = "N_0xC5FDA9F7CD48D9FF")]
#[inline]
pub fn _0xc5fda9f7cd48d9ff(p0: Entity) -> i32 {
    invoke(0xC5FDA9F7CD48D9FF, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xC6283BF84E39FF5B` — Native ID `0xC6283BF84E39FF5B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC6283BF84E39FF5B`
/// - C++ signature: `BOOL _0xC6283BF84E39FF5B(Entity p0)`
#[doc(alias = "_0xC6283BF84E39FF5B")]
#[doc(alias = "N_0xC6283BF84E39FF5B")]
#[inline]
pub fn _0xc6283bf84e39ff5b(p0: Entity) -> bool {
    invoke(0xC6283BF84E39FF5B, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xC8BFEBB65D78B4E6` — Native ID `0xC8BFEBB65D78B4E6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC8BFEBB65D78B4E6`
/// - C++ signature: `void _0xC8BFEBB65D78B4E6(Entity p0, int p1, float p2)`
#[doc(alias = "_0xC8BFEBB65D78B4E6")]
#[doc(alias = "N_0xC8BFEBB65D78B4E6")]
#[inline]
pub fn _0xc8bfebb65d78b4e6(p0: Entity, p1: i32, p2: f32) {
    invoke(0xC8BFEBB65D78B4E6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xC981A23D29869D65` — Native ID `0xC981A23D29869D65` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC981A23D29869D65`
/// - C++ signature: `BOOL _0xC981A23D29869D65(Entity p0, Hash p1)`
#[doc(alias = "_0xC981A23D29869D65")]
#[doc(alias = "N_0xC981A23D29869D65")]
#[inline]
pub fn _0xc981a23d29869d65(p0: Entity, p1: Hash) -> bool {
    invoke(0xC981A23D29869D65, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xCF8C9C9D77880E7A` — Native ID `0xCF8C9C9D77880E7A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCF8C9C9D77880E7A`
/// - C++ signature: `BOOL _0xCF8C9C9D77880E7A(Entity p0, Entity p1)`
#[doc(alias = "_0xCF8C9C9D77880E7A")]
#[doc(alias = "N_0xCF8C9C9D77880E7A")]
#[inline]
pub fn _0xcf8c9c9d77880e7a(p0: Entity, p1: Entity) -> bool {
    invoke(0xCF8C9C9D77880E7A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xCFC712C3B62452DB` — Native ID `0xCFC712C3B62452DB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCFC712C3B62452DB`
/// - C++ signature: `void _0xCFC712C3B62452DB(BOOL p0)`
#[doc(alias = "_0xCFC712C3B62452DB")]
#[doc(alias = "N_0xCFC712C3B62452DB")]
#[inline]
pub fn _0xcfc712c3b62452db(p0: bool) {
    invoke(0xCFC712C3B62452DB, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xD1B461FC37233075` — Native ID `0xD1B461FC37233075` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD1B461FC37233075`
/// - C++ signature: `BOOL _0xD1B461FC37233075(Entity p0, Any p1)`
#[doc(alias = "_0xD1B461FC37233075")]
#[doc(alias = "N_0xD1B461FC37233075")]
#[inline]
pub fn _0xd1b461fc37233075(p0: Entity, p1: Any) -> bool {
    invoke(0xD1B461FC37233075, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xD1C9210493224FBF` — Native ID `0xD1C9210493224FBF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD1C9210493224FBF`
/// - C++ signature: `void _0xD1C9210493224FBF(Entity p0, float p1)`
#[doc(alias = "_0xD1C9210493224FBF")]
#[doc(alias = "N_0xD1C9210493224FBF")]
#[inline]
pub fn _0xd1c9210493224fbf(p0: Entity, p1: f32) {
    invoke(0xD1C9210493224FBF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xD377B03B40FA2AC5` — Native ID `0xD377B03B40FA2AC5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD377B03B40FA2AC5`
/// - C++ signature: `void _0xD377B03B40FA2AC5(BOOL p0)`
#[doc(alias = "_0xD377B03B40FA2AC5")]
#[doc(alias = "N_0xD377B03B40FA2AC5")]
#[inline]
pub fn _0xd377b03b40fa2ac5(p0: bool) {
    invoke(0xD377B03B40FA2AC5, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xD5DF19643D726C73` — Native ID `0xD5DF19643D726C73` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD5DF19643D726C73`
/// - C++ signature: `void _0xD5DF19643D726C73(Entity p0, BOOL p1)`
#[doc(alias = "_0xD5DF19643D726C73")]
#[doc(alias = "N_0xD5DF19643D726C73")]
#[inline]
pub fn _0xd5df19643d726c73(p0: Entity, p1: bool) {
    invoke(0xD5DF19643D726C73, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xD6AEBF3B054E328C` — Native ID `0xD6AEBF3B054E328C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD6AEBF3B054E328C`
/// - C++ signature: `BOOL _0xD6AEBF3B054E328C(Any p0, int p1)`
#[doc(alias = "_0xD6AEBF3B054E328C")]
#[doc(alias = "N_0xD6AEBF3B054E328C")]
#[inline]
pub fn _0xd6aebf3b054e328c(p0: Any, p1: i32) -> bool {
    invoke(0xD6AEBF3B054E328C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xDA34BB10F77B476C` — Native ID `0xDA34BB10F77B476C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDA34BB10F77B476C`
/// - C++ signature: `Any _0xDA34BB10F77B476C(int p0, Any p1, int p2)`
#[doc(alias = "_0xDA34BB10F77B476C")]
#[doc(alias = "N_0xDA34BB10F77B476C")]
#[inline]
pub fn _0xda34bb10f77b476c(p0: i32, p1: Any, p2: i32) -> Any {
    invoke(0xDA34BB10F77B476C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xDC187D6CAD049810` — Native ID `0xDC187D6CAD049810` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDC187D6CAD049810`
/// - C++ signature: `void _0xDC187D6CAD049810(int p0, int p1)`
#[doc(alias = "_0xDC187D6CAD049810")]
#[doc(alias = "N_0xDC187D6CAD049810")]
#[inline]
pub fn _0xdc187d6cad049810(p0: i32, p1: i32) {
    invoke(0xDC187D6CAD049810, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xDC8C912209CD9763` — Native ID `0xDC8C912209CD9763` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDC8C912209CD9763`
/// - C++ signature: `void _0xDC8C912209CD9763(Entity p0, int p1)`
#[doc(alias = "_0xDC8C912209CD9763")]
#[doc(alias = "N_0xDC8C912209CD9763")]
#[inline]
pub fn _0xdc8c912209cd9763(p0: Entity, p1: i32) {
    invoke(0xDC8C912209CD9763, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xDD0FC4180A6C4582` — Native ID `0xDD0FC4180A6C4582` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDD0FC4180A6C4582`
/// - C++ signature: `void _0xDD0FC4180A6C4582(Entity p0, BOOL p1)`
#[doc(alias = "_0xDD0FC4180A6C4582")]
#[doc(alias = "N_0xDD0FC4180A6C4582")]
#[inline]
pub fn _0xdd0fc4180a6c4582(p0: Entity, p1: bool) {
    invoke(0xDD0FC4180A6C4582, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xE01AA75E6EB59490` — Native ID `0xE01AA75E6EB59490` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE01AA75E6EB59490`
/// - C++ signature: `void _0xE01AA75E6EB59490(Entity p0, float p1)`
#[doc(alias = "_0xE01AA75E6EB59490")]
#[doc(alias = "N_0xE01AA75E6EB59490")]
#[inline]
pub fn _0xe01aa75e6eb59490(p0: Entity, p1: f32) {
    invoke(0xE01AA75E6EB59490, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xE0650B81A99AC517` — Native ID `0xE0650B81A99AC517` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE0650B81A99AC517`
/// - C++ signature: `void _0xE0650B81A99AC517(float p0)`
#[doc(alias = "_0xE0650B81A99AC517")]
#[doc(alias = "N_0xE0650B81A99AC517")]
#[inline]
pub fn _0xe0650b81a99ac517(p0: f32) {
    invoke(0xE0650B81A99AC517, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xE0EF4FFB6A7C23C7` — Native ID `0xE0EF4FFB6A7C23C7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE0EF4FFB6A7C23C7`
/// - C++ signature: `void _0xE0EF4FFB6A7C23C7(Entity p0, BOOL p1)`
#[doc(alias = "_0xE0EF4FFB6A7C23C7")]
#[doc(alias = "N_0xE0EF4FFB6A7C23C7")]
#[inline]
pub fn _0xe0ef4ffb6a7c23c7(p0: Entity, p1: bool) {
    invoke(0xE0EF4FFB6A7C23C7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xE385B1084ABE6B63` — Native ID `0xE385B1084ABE6B63` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE385B1084ABE6B63`
/// - C++ signature: `void _0xE385B1084ABE6B63(Entity p0, int p1, float p2)`
#[doc(alias = "_0xE385B1084ABE6B63")]
#[doc(alias = "N_0xE385B1084ABE6B63")]
#[inline]
pub fn _0xe385b1084abe6b63(p0: Entity, p1: i32, p2: f32) {
    invoke(0xE385B1084ABE6B63, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xE4DD7ADCA161102B` — Native ID `0xE4DD7ADCA161102B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE4DD7ADCA161102B`
/// - C++ signature: `void _0xE4DD7ADCA161102B(Entity p0, int p1, BOOL p2, int p3, int p4)`
#[doc(alias = "_0xE4DD7ADCA161102B")]
#[doc(alias = "N_0xE4DD7ADCA161102B")]
#[inline]
pub fn _0xe4dd7adca161102b(p0: Entity, p1: i32, p2: bool, p3: i32, p4: i32) {
    invoke(0xE4DD7ADCA161102B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VEHICLE::_0xE56DFA02B0C7B1A4` — Native ID `0xE56DFA02B0C7B1A4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE56DFA02B0C7B1A4`
/// - C++ signature: `void _0xE56DFA02B0C7B1A4(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xE56DFA02B0C7B1A4")]
#[doc(alias = "N_0xE56DFA02B0C7B1A4")]
#[inline]
pub fn _0xe56dfa02b0c7b1a4(p0: Entity, p1: i32, p2: bool) {
    invoke(0xE56DFA02B0C7B1A4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xE58DF7C6A242574A` — Native ID `0xE58DF7C6A242574A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE58DF7C6A242574A`
/// - C++ signature: `void _0xE58DF7C6A242574A(Entity p0, BOOL p1)`
#[doc(alias = "_0xE58DF7C6A242574A")]
#[doc(alias = "N_0xE58DF7C6A242574A")]
#[inline]
pub fn _0xe58df7c6a242574a(p0: Entity, p1: bool) {
    invoke(0xE58DF7C6A242574A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xE6589CA2122D5D42` — Native ID `0xE6589CA2122D5D42` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE6589CA2122D5D42`
/// - C++ signature: `void _0xE6589CA2122D5D42(Entity p0, BOOL p1)`
#[doc(alias = "_0xE6589CA2122D5D42")]
#[doc(alias = "N_0xE6589CA2122D5D42")]
#[inline]
pub fn _0xe6589ca2122d5d42(p0: Entity, p1: bool) {
    invoke(0xE6589CA2122D5D42, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xE692876F0EBD24C2` — Native ID `0xE692876F0EBD24C2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE692876F0EBD24C2`
/// - C++ signature: `void _0xE692876F0EBD24C2(Entity p0, float p1)`
#[doc(alias = "_0xE692876F0EBD24C2")]
#[doc(alias = "N_0xE692876F0EBD24C2")]
#[inline]
pub fn _0xe692876f0ebd24c2(p0: Entity, p1: f32) {
    invoke(0xE692876F0EBD24C2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xE80895E54AD301C5` — Native ID `0xE80895E54AD301C5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE80895E54AD301C5`
/// - C++ signature: `void _0xE80895E54AD301C5(Entity p0, BOOL p1)`
#[doc(alias = "_0xE80895E54AD301C5")]
#[doc(alias = "N_0xE80895E54AD301C5")]
#[inline]
pub fn _0xe80895e54ad301c5(p0: Entity, p1: bool) {
    invoke(0xE80895E54AD301C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xE8C4A6C5DC9806C9` — Native ID `0xE8C4A6C5DC9806C9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE8C4A6C5DC9806C9`
/// - C++ signature: `BOOL _0xE8C4A6C5DC9806C9(Entity p0)`
#[doc(alias = "_0xE8C4A6C5DC9806C9")]
#[doc(alias = "N_0xE8C4A6C5DC9806C9")]
#[inline]
pub fn _0xe8c4a6c5dc9806c9(p0: Entity) -> bool {
    invoke(0xE8C4A6C5DC9806C9, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xE92A63AAFC1B8176` — Native ID `0xE92A63AAFC1B8176` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE92A63AAFC1B8176`
/// - C++ signature: `void _0xE92A63AAFC1B8176(int p0, BOOL p1)`
#[doc(alias = "_0xE92A63AAFC1B8176")]
#[doc(alias = "N_0xE92A63AAFC1B8176")]
#[inline]
pub fn _0xe92a63aafc1b8176(p0: i32, p1: bool) {
    invoke(0xE92A63AAFC1B8176, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xEAFCEB0E8164EABF` — Native ID `0xEAFCEB0E8164EABF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEAFCEB0E8164EABF`
/// - C++ signature: `BOOL _0xEAFCEB0E8164EABF(Any p0)`
#[doc(alias = "_0xEAFCEB0E8164EABF")]
#[doc(alias = "N_0xEAFCEB0E8164EABF")]
#[inline]
pub fn _0xeafceb0e8164eabf(p0: Any) -> bool {
    invoke(0xEAFCEB0E8164EABF, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xEE1A7C2D94AC0B47` — Native ID `0xEE1A7C2D94AC0B47` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE1A7C2D94AC0B47`
/// - C++ signature: `void _0xEE1A7C2D94AC0B47(Entity p0, BOOL p1)`
#[doc(alias = "_0xEE1A7C2D94AC0B47")]
#[doc(alias = "N_0xEE1A7C2D94AC0B47")]
#[inline]
pub fn _0xee1a7c2d94ac0b47(p0: Entity, p1: bool) {
    invoke(0xEE1A7C2D94AC0B47, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xEEDDB7D504899937` — Native ID `0xEEDDB7D504899937` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEEDDB7D504899937`
/// - C++ signature: `void _0xEEDDB7D504899937(int p0, int p1, BOOL p2)`
#[doc(alias = "_0xEEDDB7D504899937")]
#[doc(alias = "N_0xEEDDB7D504899937")]
#[inline]
pub fn _0xeeddb7d504899937(p0: i32, p1: i32, p2: bool) {
    invoke(0xEEDDB7D504899937, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xEF04CB3267A60B06` — Native ID `0xEF04CB3267A60B06` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF04CB3267A60B06`
/// - C++ signature: `void _0xEF04CB3267A60B06(Entity p0)`
#[doc(alias = "_0xEF04CB3267A60B06")]
#[doc(alias = "N_0xEF04CB3267A60B06")]
#[inline]
pub fn _0xef04cb3267a60b06(p0: Entity) {
    invoke(0xEF04CB3267A60B06, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xEF7185CF3B34C7C6` — Native ID `0xEF7185CF3B34C7C6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF7185CF3B34C7C6`
/// - C++ signature: `void _0xEF7185CF3B34C7C6(Entity p0, BOOL p1)`
#[doc(alias = "_0xEF7185CF3B34C7C6")]
#[doc(alias = "N_0xEF7185CF3B34C7C6")]
#[inline]
pub fn _0xef7185cf3b34c7c6(p0: Entity, p1: bool) {
    invoke(0xEF7185CF3B34C7C6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xF130C437FD58B580` — Native ID `0xF130C437FD58B580` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF130C437FD58B580`
/// - C++ signature: `void _0xF130C437FD58B580(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xF130C437FD58B580")]
#[doc(alias = "N_0xF130C437FD58B580")]
#[inline]
pub fn _0xf130c437fd58b580(p0: Entity, p1: i32, p2: bool) {
    invoke(0xF130C437FD58B580, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_0xF1A556FF345A1F7A` — Native ID `0xF1A556FF345A1F7A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF1A556FF345A1F7A`
/// - C++ signature: `void _0xF1A556FF345A1F7A(Entity p0, BOOL p1)`
#[doc(alias = "_0xF1A556FF345A1F7A")]
#[doc(alias = "N_0xF1A556FF345A1F7A")]
#[inline]
pub fn _0xf1a556ff345a1f7a(p0: Entity, p1: bool) {
    invoke(0xF1A556FF345A1F7A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xF293FF178DF6CD4B` — Native ID `0xF293FF178DF6CD4B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF293FF178DF6CD4B`
/// - C++ signature: `void _0xF293FF178DF6CD4B(Entity p0, BOOL p1)`
#[doc(alias = "_0xF293FF178DF6CD4B")]
#[doc(alias = "N_0xF293FF178DF6CD4B")]
#[inline]
pub fn _0xf293ff178df6cd4b(p0: Entity, p1: bool) {
    invoke(0xF293FF178DF6CD4B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xF572D40E6E37C972` — Native ID `0xF572D40E6E37C972` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF572D40E6E37C972`
/// - C++ signature: `void _0xF572D40E6E37C972(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "_0xF572D40E6E37C972")]
#[doc(alias = "N_0xF572D40E6E37C972")]
#[inline]
pub fn _0xf572d40e6e37c972(p0: Entity, p1: i32, p2: i32, p3: i32) {
    invoke(0xF572D40E6E37C972, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::_0xF5794C05D9290ABC` — Native ID `0xF5794C05D9290ABC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF5794C05D9290ABC`
/// - C++ signature: `Any _0xF5794C05D9290ABC(Entity p0)`
#[doc(alias = "_0xF5794C05D9290ABC")]
#[doc(alias = "N_0xF5794C05D9290ABC")]
#[inline]
pub fn _0xf5794c05d9290abc(p0: Entity) -> Any {
    invoke(0xF5794C05D9290ABC, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xF6EEA69D3C3FC26A` — Native ID `0xF6EEA69D3C3FC26A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF6EEA69D3C3FC26A`
/// - C++ signature: `BOOL _0xF6EEA69D3C3FC26A(Entity p0)`
#[doc(alias = "_0xF6EEA69D3C3FC26A")]
#[doc(alias = "N_0xF6EEA69D3C3FC26A")]
#[inline]
pub fn _0xf6eea69d3c3fc26a(p0: Entity) -> bool {
    invoke(0xF6EEA69D3C3FC26A, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_0xF93F240A8AF21800` — Native ID `0xF93F240A8AF21800` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF93F240A8AF21800`
/// - C++ signature: `void _0xF93F240A8AF21800(int p0, int p1)`
#[doc(alias = "_0xF93F240A8AF21800")]
#[doc(alias = "N_0xF93F240A8AF21800")]
#[inline]
pub fn _0xf93f240a8af21800(p0: i32, p1: i32) {
    invoke(0xF93F240A8AF21800, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xFA465116B7A4FA10` — Native ID `0xFA465116B7A4FA10` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFA465116B7A4FA10`
/// - C++ signature: `void _0xFA465116B7A4FA10(Entity p0, BOOL p1)`
#[doc(alias = "_0xFA465116B7A4FA10")]
#[doc(alias = "N_0xFA465116B7A4FA10")]
#[inline]
pub fn _0xfa465116b7a4fa10(p0: Entity, p1: bool) {
    invoke(0xFA465116B7A4FA10, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xFA91C563F03ADBB8` — Native ID `0xFA91C563F03ADBB8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFA91C563F03ADBB8`
/// - C++ signature: `void _0xFA91C563F03ADBB8(Vector3 p0, int p1)`
#[doc(alias = "_0xFA91C563F03ADBB8")]
#[doc(alias = "N_0xFA91C563F03ADBB8")]
#[inline]
pub fn _0xfa91c563f03adbb8(p0: Vector3, p1: i32) {
    invoke(0xFA91C563F03ADBB8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xFC851E041F21E0DA` — Native ID `0xFC851E041F21E0DA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFC851E041F21E0DA`
/// - C++ signature: `BOOL _0xFC851E041F21E0DA(Entity p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12)`
#[doc(alias = "_0xFC851E041F21E0DA")]
#[doc(alias = "N_0xFC851E041F21E0DA")]
#[inline]
pub fn _0xfc851e041f21e0da(p0: Entity, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any) -> bool {
    invoke(0xFC851E041F21E0DA, |args| {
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
    })
}

/// `VEHICLE::_0xFED1D54B28B0B6C3` — Native ID `0xFED1D54B28B0B6C3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFED1D54B28B0B6C3`
/// - C++ signature: `void _0xFED1D54B28B0B6C3(Entity p0, BOOL p1)`
#[doc(alias = "_0xFED1D54B28B0B6C3")]
#[doc(alias = "N_0xFED1D54B28B0B6C3")]
#[inline]
pub fn _0xfed1d54b28b0b6c3(p0: Entity, p1: bool) {
    invoke(0xFED1D54B28B0B6C3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_0xFFE64C367C8FF442` — Native ID `0xFFE64C367C8FF442` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFFE64C367C8FF442`
/// - C++ signature: `void _0xFFE64C367C8FF442(Entity p0, BOOL p1)`
#[doc(alias = "_0xFFE64C367C8FF442")]
#[doc(alias = "N_0xFFE64C367C8FF442")]
#[inline]
pub fn _0xffe64c367c8ff442(p0: Entity, p1: bool) {
    invoke(0xFFE64C367C8FF442, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_GET_NUM_CARS_FROM_TRAIN_CONFIG` — Native ID `0xA357B0379CABDC2A` (`guide`).
///
/// - FiveM Lua alias: `_GetNumCarsFromTrainConfig`
/// - C++ signature: `Hash _GET_NUM_CARS_FROM_TRAIN_CONFIG(Hash p0)`
#[doc(alias = "_GET_NUM_CARS_FROM_TRAIN_CONFIG")]
#[doc(alias = "_GetNumCarsFromTrainConfig")]
#[inline]
pub fn _get_num_cars_from_train_config(p0: Hash) -> Hash {
    invoke(0xA357B0379CABDC2A, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_GET_TRAIN_CAR` — Native ID `0x5E32AF5A98E5F836` (`guide`).
///
/// - FiveM Lua alias: `_GetTrainCar`
/// - C++ signature: `Entity _GET_TRAIN_CAR(Entity p0)`
#[doc(alias = "_GET_TRAIN_CAR")]
#[doc(alias = "_GetTrainCar")]
#[inline]
pub fn _get_train_car(p0: Entity) -> Entity {
    invoke(0x5E32AF5A98E5F836, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_GET_TRAIN_CARRIAGE_TRAILER_NUMBER` — Native ID `0x3CED96829F482E23` (`guide`).
///
/// - FiveM Lua alias: `_GetTrainCarriageTrailerNumber`
/// - C++ signature: `int _GET_TRAIN_CARRIAGE_TRAILER_NUMBER(Entity p0)`
#[doc(alias = "_GET_TRAIN_CARRIAGE_TRAILER_NUMBER")]
#[doc(alias = "_GetTrainCarriageTrailerNumber")]
#[inline]
pub fn _get_train_carriage_trailer_number(p0: Entity) -> i32 {
    invoke(0x3CED96829F482E23, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_GET_TRAIN_MODEL_FROM_TRAIN_CONFIG_BY_CAR_INDEX` — Native ID `0x60660F2A720A095E` (`guide`).
///
/// - FiveM Lua alias: `_GetTrainModelFromTrainConfigByCarIndex`
/// - C++ signature: `Hash _GET_TRAIN_MODEL_FROM_TRAIN_CONFIG_BY_CAR_INDEX(Hash p0, int p1)`
#[doc(alias = "_GET_TRAIN_MODEL_FROM_TRAIN_CONFIG_BY_CAR_INDEX")]
#[doc(alias = "_GetTrainModelFromTrainConfigByCarIndex")]
#[inline]
pub fn _get_train_model_from_train_config_by_car_index(p0: Hash, p1: i32) -> Hash {
    invoke(0x60660F2A720A095E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_HAS_TRAIN_LOADED` — Native ID `0x2AF6DFA142C3B5D1` (`guide`).
///
/// - FiveM Lua alias: `_HasTrainLoaded`
/// - C++ signature: `BOOL _HAS_TRAIN_LOADED(Entity p0)`
#[doc(alias = "_HAS_TRAIN_LOADED")]
#[doc(alias = "_HasTrainLoaded")]
#[inline]
pub fn _has_train_loaded(p0: Entity) -> bool {
    invoke(0x2AF6DFA142C3B5D1, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_IS_BOAT_GROUNDED` — Native ID `0x89DD2F14CF2794D4` (`guide`).
///
/// - FiveM Lua alias: `_IsBoatGrounded`
/// - C++ signature: `BOOL _IS_BOAT_GROUNDED(Entity p0, float p1, float p2)`
#[doc(alias = "_IS_BOAT_GROUNDED")]
#[doc(alias = "_IsBoatGrounded")]
#[inline]
pub fn _is_boat_grounded(p0: Entity, p1: f32, p2: f32) -> bool {
    invoke(0x89DD2F14CF2794D4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_IS_VEHICLE_BROUGHT_TO_HALT` — Native ID `0xFC25F193BFBAD843` (`guide`).
///
/// - FiveM Lua alias: `_IsVehicleBroughtToHalt`
/// - C++ signature: `BOOL _IS_VEHICLE_BROUGHT_TO_HALT(Entity p0)`
#[doc(alias = "_IS_VEHICLE_BROUGHT_TO_HALT")]
#[doc(alias = "_IsVehicleBroughtToHalt")]
#[inline]
pub fn _is_vehicle_brought_to_halt(p0: Entity) -> bool {
    invoke(0xFC25F193BFBAD843, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_IS_VEHICLE_DOOR_BROKEN` — Native ID `0xFD52CBFD168644A9` (`guide`).
///
/// - FiveM Lua alias: `_IsVehicleDoorBroken`
/// - C++ signature: `BOOL _IS_VEHICLE_DOOR_BROKEN(Entity p0, int p1)`
#[doc(alias = "_IS_VEHICLE_DOOR_BROKEN")]
#[doc(alias = "_IsVehicleDoorBroken")]
#[inline]
pub fn _is_vehicle_door_broken(p0: Entity, p1: i32) -> bool {
    invoke(0xFD52CBFD168644A9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_SET_ALL_VEHICLE_GENERATORS_DISABLED_FOR_VOLUME` — Native ID `0x0F2D2B4ABDB00346` (`guide`).
///
/// - FiveM Lua alias: `_SetAllVehicleGeneratorsDisabledForVolume`
/// - C++ signature: `void _SET_ALL_VEHICLE_GENERATORS_DISABLED_FOR_VOLUME(int p0, BOOL p1, BOOL p2)`
#[doc(alias = "_SET_ALL_VEHICLE_GENERATORS_DISABLED_FOR_VOLUME")]
#[doc(alias = "_SetAllVehicleGeneratorsDisabledForVolume")]
#[inline]
pub fn _set_all_vehicle_generators_disabled_for_volume(p0: i32, p1: bool, p2: bool) {
    invoke(0x0F2D2B4ABDB00346, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_SET_CARGO_COMPARTMENT_OPEN` — Native ID `0x962F0852091C2C77` (`guide`).
///
/// - FiveM Lua alias: `_SetCargoCompartmentOpen`
/// - C++ signature: `void _SET_CARGO_COMPARTMENT_OPEN(Entity p0, BOOL p1, BOOL p2, int p3)`
#[doc(alias = "_SET_CARGO_COMPARTMENT_OPEN")]
#[doc(alias = "_SetCargoCompartmentOpen")]
#[inline]
pub fn _set_cargo_compartment_open(p0: Entity, p1: bool, p2: bool, p3: i32) {
    invoke(0x962F0852091C2C77, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VEHICLE::_SET_TRAIN_DESTRUCTION_ENABLED` — Native ID `0x866F7F5FF81D1DE1` (`guide`).
///
/// - FiveM Lua alias: `_SetTrainDestructionEnabled`
/// - C++ signature: `void _SET_TRAIN_DESTRUCTION_ENABLED(Entity p0, BOOL p1)`
#[doc(alias = "_SET_TRAIN_DESTRUCTION_ENABLED")]
#[doc(alias = "_SetTrainDestructionEnabled")]
#[inline]
pub fn _set_train_destruction_enabled(p0: Entity, p1: bool) {
    invoke(0x866F7F5FF81D1DE1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_SET_TRAIN_LEAVE_STATION` — Native ID `0x88B978908781BCB8` (`guide`).
///
/// - FiveM Lua alias: `_SetTrainLeaveStation`
/// - C++ signature: `void _SET_TRAIN_LEAVE_STATION(Entity p0)`
#[doc(alias = "_SET_TRAIN_LEAVE_STATION")]
#[doc(alias = "_SetTrainLeaveStation")]
#[inline]
pub fn _set_train_leave_station(p0: Entity) {
    invoke(0x88B978908781BCB8, |args| {
        push_arg(args, &p0);
    })
}

/// `VEHICLE::_SET_VEHICLE_MUD_LEVEL` — Native ID `0x9B34CD75B2EA1B68` (`guide`).
///
/// - FiveM Lua alias: `_SetVehicleMudLevel`
/// - C++ signature: `void _SET_VEHICLE_MUD_LEVEL(Entity p0, float p1)`
#[doc(alias = "_SET_VEHICLE_MUD_LEVEL")]
#[doc(alias = "_SetVehicleMudLevel")]
#[inline]
pub fn _set_vehicle_mud_level(p0: Entity, p1: f32) {
    invoke(0x9B34CD75B2EA1B68, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_SET_VEHICLE_ROAD_LINK_FORCED` — Native ID `0x29FD7AC33D19D987` (`guide`).
///
/// - FiveM Lua alias: `_SetVehicleRoadLinkForced`
/// - C++ signature: `void _SET_VEHICLE_ROAD_LINK_FORCED(Entity p0, Vector3 p1, Vector3 p2)`
#[doc(alias = "_SET_VEHICLE_ROAD_LINK_FORCED")]
#[doc(alias = "_SetVehicleRoadLinkForced")]
#[inline]
pub fn _set_vehicle_road_link_forced(p0: Entity, p1: Vector3, p2: Vector3) {
    invoke(0x29FD7AC33D19D987, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VEHICLE::_SET_VEHICLE_WET_LEVEL` — Native ID `0x9042E078A5544F60` (`guide`).
///
/// - FiveM Lua alias: `_SetVehicleWetLevel`
/// - C++ signature: `void _SET_VEHICLE_WET_LEVEL(Entity p0, float p1)`
#[doc(alias = "_SET_VEHICLE_WET_LEVEL")]
#[doc(alias = "_SetVehicleWetLevel")]
#[inline]
pub fn _set_vehicle_wet_level(p0: Entity, p1: f32) {
    invoke(0x9042E078A5544F60, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VEHICLE::_TRIGGER_TRAIN_WHISTLE` — Native ID `0x9CA33D4D301EDD13` (`guide`).
///
/// - FiveM Lua alias: `_TriggerTrainWhistle`
/// - C++ signature: `void _TRIGGER_TRAIN_WHISTLE(Entity p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_TRIGGER_TRAIN_WHISTLE")]
#[doc(alias = "_TriggerTrainWhistle")]
#[inline]
pub fn _trigger_train_whistle(p0: Entity, p1: i32, p2: bool, p3: bool) {
    invoke(0x9CA33D4D301EDD13, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}
