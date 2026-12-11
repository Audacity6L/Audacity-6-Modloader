//! GTA VI `TASK` native functions (407 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `TASK::ADD_FLEE_TARGET_PED` — Native ID `0x7DB69A82C6DC136A` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `AddFleeTargetPed`
/// - C++ signature: `void ADD_FLEE_TARGET_PED(Entity p0, Entity p1, float p2)`
#[doc(alias = "ADD_FLEE_TARGET_PED")]
#[doc(alias = "AddFleeTargetPed")]
#[inline]
pub fn add_flee_target_ped(p0: Entity, p1: Entity, p2: f32) {
    invoke(0x7DB69A82C6DC136A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::ASSISTED_MOVEMENT_SET_ROUTE_PROPERTIES` — Native ID `0x48E9D1E42AFFD287` (`corroborated`).
///
/// - FiveM Lua alias: `AssistedMovementSetRouteProperties`
/// - C++ signature: `void ASSISTED_MOVEMENT_SET_ROUTE_PROPERTIES(int p0, int p1)`
#[doc(alias = "ASSISTED_MOVEMENT_SET_ROUTE_PROPERTIES")]
#[doc(alias = "AssistedMovementSetRouteProperties")]
#[inline]
pub fn assisted_movement_set_route_properties(p0: i32, p1: i32) {
    invoke(0x48E9D1E42AFFD287, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::CAN_START_ITEM_INTERACTION` — Native ID `0x09D93418D2E643B2` (`corroborated`).
///
/// - FiveM Lua alias: `CanStartItemInteraction`
/// - C++ signature: `BOOL CAN_START_ITEM_INTERACTION(Entity p0, Any p1)`
#[doc(alias = "CAN_START_ITEM_INTERACTION")]
#[doc(alias = "CanStartItemInteraction")]
#[inline]
pub fn can_start_item_interaction(p0: Entity, p1: Any) -> bool {
    invoke(0x09D93418D2E643B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::CLEAR_PED_SECONDARY_TASK` — Native ID `0x06DF28F8E8931309` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedSecondaryTask`
/// - C++ signature: `void CLEAR_PED_SECONDARY_TASK(Entity p0)`
#[doc(alias = "CLEAR_PED_SECONDARY_TASK")]
#[doc(alias = "ClearPedSecondaryTask")]
#[inline]
pub fn clear_ped_secondary_task(p0: Entity) {
    invoke(0x06DF28F8E8931309, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::CLEAR_PED_TASKS` — Native ID `0xE9500D321E10C3ED` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedTasks`
/// - C++ signature: `void CLEAR_PED_TASKS(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "CLEAR_PED_TASKS")]
#[doc(alias = "ClearPedTasks")]
#[inline]
pub fn clear_ped_tasks(p0: Entity, p1: bool, p2: bool) {
    invoke(0xE9500D321E10C3ED, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::CLEAR_PED_TASKS_IMMEDIATELY` — Native ID `0x834CDF67555CB075` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedTasksImmediately`
/// - C++ signature: `void CLEAR_PED_TASKS_IMMEDIATELY(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "CLEAR_PED_TASKS_IMMEDIATELY")]
#[doc(alias = "ClearPedTasksImmediately")]
#[inline]
pub fn clear_ped_tasks_immediately(p0: Entity, p1: bool, p2: bool) {
    invoke(0x834CDF67555CB075, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::CLEAR_SEQUENCE_TASK` — Native ID `0x63B77273C7BEBDD1` (`corroborated`).
///
/// - FiveM Lua alias: `ClearSequenceTask`
/// - C++ signature: `void CLEAR_SEQUENCE_TASK(Any p0)`
#[doc(alias = "CLEAR_SEQUENCE_TASK")]
#[doc(alias = "ClearSequenceTask")]
#[inline]
pub fn clear_sequence_task(p0: Any) {
    invoke(0x63B77273C7BEBDD1, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::CLOSE_SEQUENCE_TASK` — Native ID `0x619C9F34C618D436` (`corroborated`).
///
/// - FiveM Lua alias: `CloseSequenceTask`
/// - C++ signature: `void CLOSE_SEQUENCE_TASK(int p0)`
#[doc(alias = "CLOSE_SEQUENCE_TASK")]
#[doc(alias = "CloseSequenceTask")]
#[inline]
pub fn close_sequence_task(p0: i32) {
    invoke(0x619C9F34C618D436, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::CREATE_SCENARIO_POINT_HASH` — Native ID `0xBE24A75E6B48BA31` (`corroborated`).
///
/// - FiveM Lua alias: `CreateScenarioPointHash`
/// - C++ signature: `Entity CREATE_SCENARIO_POINT_HASH(Entity p0, Hash p1, Vector3 p2, float p3, Any p4, float p5, BOOL p6)`
#[doc(alias = "CREATE_SCENARIO_POINT_HASH")]
#[doc(alias = "CreateScenarioPointHash")]
#[inline]
pub fn create_scenario_point_hash(p0: Entity, p1: Hash, p2: Vector3, p3: f32, p4: Any, p5: f32, p6: bool) -> Entity {
    invoke(0xBE24A75E6B48BA31, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::CREATE_SCENARIO_POINT_HASH_ATTACHED_TO_ENTITY` — Native ID `0x658BF9B286B54EC8` (`corroborated`).
///
/// - FiveM Lua alias: `CreateScenarioPointHashAttachedToEntity`
/// - C++ signature: `Entity CREATE_SCENARIO_POINT_HASH_ATTACHED_TO_ENTITY(Entity p0, Entity p1, Hash p2, Vector3 p3, float p4, Any p5, float p6, BOOL p7)`
#[doc(alias = "CREATE_SCENARIO_POINT_HASH_ATTACHED_TO_ENTITY")]
#[doc(alias = "CreateScenarioPointHashAttachedToEntity")]
#[inline]
pub fn create_scenario_point_hash_attached_to_entity(p0: Entity, p1: Entity, p2: Hash, p3: Vector3, p4: f32, p5: Any, p6: f32, p7: bool) -> Entity {
    invoke(0x658BF9B286B54EC8, |args| {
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

/// `TASK::CUFF_PED` — Native ID `0x69182E8B867EFC85` (`corroborated`).
///
/// - FiveM Lua alias: `CuffPed`
/// - C++ signature: `void CUFF_PED(Entity p0)`
#[doc(alias = "CUFF_PED")]
#[doc(alias = "CuffPed")]
#[inline]
pub fn cuff_ped(p0: Entity) {
    invoke(0x69182E8B867EFC85, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::DOES_SCENARIO_POINT_EXIST` — Native ID `0x69186B2E7BEB8A53` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `DoesScenarioPointExist`
/// - C++ signature: `BOOL DOES_SCENARIO_POINT_EXIST(Entity p0)`
#[doc(alias = "DOES_SCENARIO_POINT_EXIST")]
#[doc(alias = "DoesScenarioPointExist")]
#[inline]
pub fn does_scenario_point_exist(p0: Entity) -> bool {
    invoke(0x69186B2E7BEB8A53, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::DOES_SCRIPTED_COVER_POINT_EXIST_AT_COORDS` — Native ID `0xAAE34B2F8AF34C8E` (`inferred-medium`).
///
/// - FiveM Lua alias: `DoesScriptedCoverPointExistAtCoords`
/// - C++ signature: `BOOL DOES_SCRIPTED_COVER_POINT_EXIST_AT_COORDS(Entity p0, Entity p1, BOOL p2, BOOL p3)`
#[doc(alias = "DOES_SCRIPTED_COVER_POINT_EXIST_AT_COORDS")]
#[doc(alias = "DoesScriptedCoverPointExistAtCoords")]
#[inline]
pub fn does_scripted_cover_point_exist_at_coords(p0: Entity, p1: Entity, p2: bool, p3: bool) -> bool {
    invoke(0xAAE34B2F8AF34C8E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::FIND_SCENARIO_OF_TYPE_HASH` — Native ID `0x068F2E6F0ACC2970` (`corroborated`).
///
/// - FiveM Lua alias: `FindScenarioOfTypeHash`
/// - C++ signature: `Entity FIND_SCENARIO_OF_TYPE_HASH(Vector3 p0, Hash p1, float p2, BOOL p3, BOOL p4)`
#[doc(alias = "FIND_SCENARIO_OF_TYPE_HASH")]
#[doc(alias = "FindScenarioOfTypeHash")]
#[inline]
pub fn find_scenario_of_type_hash(p0: Vector3, p1: Hash, p2: f32, p3: bool, p4: bool) -> Entity {
    invoke(0x068F2E6F0ACC2970, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::GET_ACTIVE_VEHICLE_MISSION_TYPE` — Native ID `0x1A12B354ACB51459` (`corroborated`).
///
/// - FiveM Lua alias: `GetActiveVehicleMissionType`
/// - C++ signature: `Hash GET_ACTIVE_VEHICLE_MISSION_TYPE(Entity p0)`
#[doc(alias = "GET_ACTIVE_VEHICLE_MISSION_TYPE")]
#[doc(alias = "GetActiveVehicleMissionType")]
#[inline]
pub fn get_active_vehicle_mission_type(p0: Entity) -> Hash {
    invoke(0x1A12B354ACB51459, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_IS_CARRIABLE_ENTITY` — Native ID `0xBC363069F33018D4` (`corroborated`).
///
/// - FiveM Lua alias: `GetIsCarriableEntity`
/// - C++ signature: `BOOL GET_IS_CARRIABLE_ENTITY(Entity p0)`
#[doc(alias = "GET_IS_CARRIABLE_ENTITY")]
#[doc(alias = "GetIsCarriableEntity")]
#[inline]
pub fn get_is_carriable_entity(p0: Entity) -> bool {
    invoke(0xBC363069F33018D4, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_IS_TASK_ACTIVE` — Native ID `0x3855BEAA4F89FCCE` (`corroborated`).
///
/// - FiveM Lua alias: `GetIsTaskActive`
/// - C++ signature: `BOOL GET_IS_TASK_ACTIVE(Entity p0, int p1)`
#[doc(alias = "GET_IS_TASK_ACTIVE")]
#[doc(alias = "GetIsTaskActive")]
#[inline]
pub fn get_is_task_active(p0: Entity, p1: i32) -> bool {
    invoke(0x3855BEAA4F89FCCE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::GET_IS_WAYPOINT_RECORDING_LOADED` — Native ID `0x5FF9C3A234B17417` (`corroborated`).
///
/// - FiveM Lua alias: `GetIsWaypointRecordingLoaded`
/// - C++ signature: `BOOL GET_IS_WAYPOINT_RECORDING_LOADED(int p0)`
#[doc(alias = "GET_IS_WAYPOINT_RECORDING_LOADED")]
#[doc(alias = "GetIsWaypointRecordingLoaded")]
#[inline]
pub fn get_is_waypoint_recording_loaded(p0: i32) -> bool {
    invoke(0x5FF9C3A234B17417, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_ITEM_INTERACTION_ITEM_ID` — Native ID `0x442FF77C7FBBDA3B` (`corroborated`).
///
/// - FiveM Lua alias: `GetItemInteractionItemId`
/// - C++ signature: `Hash GET_ITEM_INTERACTION_ITEM_ID(Entity p0, BOOL p1)`
#[doc(alias = "GET_ITEM_INTERACTION_ITEM_ID")]
#[doc(alias = "GetItemInteractionItemId")]
#[inline]
pub fn get_item_interaction_item_id(p0: Entity, p1: bool) -> Hash {
    invoke(0x442FF77C7FBBDA3B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::GET_ITEM_INTERACTION_STATE` — Native ID `0x390A1492955C235D` (`corroborated`).
///
/// - FiveM Lua alias: `GetItemInteractionState`
/// - C++ signature: `Hash GET_ITEM_INTERACTION_STATE(Entity p0)`
#[doc(alias = "GET_ITEM_INTERACTION_STATE")]
#[doc(alias = "GetItemInteractionState")]
#[inline]
pub fn get_item_interaction_state(p0: Entity) -> Hash {
    invoke(0x390A1492955C235D, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_NAVMESH_ROUTE_DISTANCE_REMAINING` — Native ID `0x238B29D2390A3F43` (`corroborated`).
///
/// - FiveM Lua alias: `GetNavmeshRouteDistanceRemaining`
/// - C++ signature: `Hash GET_NAVMESH_ROUTE_DISTANCE_REMAINING(Entity p0, Any p1, Any p2)`
#[doc(alias = "GET_NAVMESH_ROUTE_DISTANCE_REMAINING")]
#[doc(alias = "GetNavmeshRouteDistanceRemaining")]
#[inline]
pub fn get_navmesh_route_distance_remaining(p0: Entity, p1: Any, p2: Any) -> Hash {
    invoke(0x238B29D2390A3F43, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::GET_NAVMESH_ROUTE_RESULT` — Native ID `0xC7D5F0579CD17CE0` (`corroborated`).
///
/// - FiveM Lua alias: `GetNavmeshRouteResult`
/// - C++ signature: `Hash GET_NAVMESH_ROUTE_RESULT(Entity p0)`
#[doc(alias = "GET_NAVMESH_ROUTE_RESULT")]
#[doc(alias = "GetNavmeshRouteResult")]
#[inline]
pub fn get_navmesh_route_result(p0: Entity) -> Hash {
    invoke(0xC7D5F0579CD17CE0, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_PED_DESIRED_MOVE_BLEND_RATIO` — Native ID `0x357AEC127AE82B59` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedDesiredMoveBlendRatio`
/// - C++ signature: `float GET_PED_DESIRED_MOVE_BLEND_RATIO(Entity p0)`
#[doc(alias = "GET_PED_DESIRED_MOVE_BLEND_RATIO")]
#[doc(alias = "GetPedDesiredMoveBlendRatio")]
#[inline]
pub fn get_ped_desired_move_blend_ratio(p0: Entity) -> f32 {
    invoke(0x357AEC127AE82B59, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_PED_WAYPOINT_PROGRESS` — Native ID `0xAFFE1F6BD8DF5558` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedWaypointProgress`
/// - C++ signature: `int GET_PED_WAYPOINT_PROGRESS(Entity p0)`
#[doc(alias = "GET_PED_WAYPOINT_PROGRESS")]
#[doc(alias = "GetPedWaypointProgress")]
#[inline]
pub fn get_ped_waypoint_progress(p0: Entity) -> i32 {
    invoke(0xAFFE1F6BD8DF5558, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_SCENARIO_POINTS_IN_AREA` — Native ID `0x1421E34ACBA13C48` (`corroborated`).
///
/// - FiveM Lua alias: `GetScenarioPointsInArea`
/// - C++ signature: `int GET_SCENARIO_POINTS_IN_AREA(Vector3 p0, float p1, Any p2)`
#[doc(alias = "GET_SCENARIO_POINTS_IN_AREA")]
#[doc(alias = "GetScenarioPointsInArea")]
#[inline]
pub fn get_scenario_points_in_area(p0: Vector3, p1: f32, p2: Any) -> i32 {
    invoke(0x1421E34ACBA13C48, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::GET_SCRIPTED_COVER_POINT_COORDS` — Native ID `0x03D5C17AA6B5EFD7` (`corroborated`).
///
/// - FiveM Lua alias: `GetScriptedCoverPointCoords`
/// - C++ signature: `Vector3 GET_SCRIPTED_COVER_POINT_COORDS(int p0)`
#[doc(alias = "GET_SCRIPTED_COVER_POINT_COORDS")]
#[doc(alias = "GetScriptedCoverPointCoords")]
#[inline]
pub fn get_scripted_cover_point_coords(p0: i32) -> Vector3 {
    invoke(0x03D5C17AA6B5EFD7, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_SCRIPT_TASK_STATUS` — Native ID `0x79CD772A880E4147` (`corroborated`).
///
/// - FiveM Lua alias: `GetScriptTaskStatus`
/// - C++ signature: `int GET_SCRIPT_TASK_STATUS(Entity p0, Hash p1, BOOL p2)`
#[doc(alias = "GET_SCRIPT_TASK_STATUS")]
#[doc(alias = "GetScriptTaskStatus")]
#[inline]
pub fn get_script_task_status(p0: Entity, p1: Hash, p2: bool) -> i32 {
    invoke(0x79CD772A880E4147, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::GET_SEQUENCE_PROGRESS` — Native ID `0x01E1CACCFF56FEF3` (`corroborated`).
///
/// - FiveM Lua alias: `GetSequenceProgress`
/// - C++ signature: `int GET_SEQUENCE_PROGRESS(Entity p0)`
#[doc(alias = "GET_SEQUENCE_PROGRESS")]
#[doc(alias = "GetSequenceProgress")]
#[inline]
pub fn get_sequence_progress(p0: Entity) -> i32 {
    invoke(0x01E1CACCFF56FEF3, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_VEHICLE_WAYPOINT_PROGRESS` — Native ID `0x03991EA667DB3007` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleWaypointProgress`
/// - C++ signature: `int GET_VEHICLE_WAYPOINT_PROGRESS(Entity p0)`
#[doc(alias = "GET_VEHICLE_WAYPOINT_PROGRESS")]
#[doc(alias = "GetVehicleWaypointProgress")]
#[inline]
pub fn get_vehicle_waypoint_progress(p0: Entity) -> i32 {
    invoke(0x03991EA667DB3007, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_VEHICLE_WAYPOINT_TARGET_POINT` — Native ID `0x7461A442BE949D53` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleWaypointTargetPoint`
/// - C++ signature: `int GET_VEHICLE_WAYPOINT_TARGET_POINT(Entity p0)`
#[doc(alias = "GET_VEHICLE_WAYPOINT_TARGET_POINT")]
#[doc(alias = "GetVehicleWaypointTargetPoint")]
#[inline]
pub fn get_vehicle_waypoint_target_point(p0: Entity) -> i32 {
    invoke(0x7461A442BE949D53, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::GET_WAYPOINT_DISTANCE_ALONG_ROUTE` — Native ID `0x789C1B685A4896FA` (`corroborated`).
///
/// - FiveM Lua alias: `GetWaypointDistanceAlongRoute`
/// - C++ signature: `float GET_WAYPOINT_DISTANCE_ALONG_ROUTE(int p0, int p1)`
#[doc(alias = "GET_WAYPOINT_DISTANCE_ALONG_ROUTE")]
#[doc(alias = "GetWaypointDistanceAlongRoute")]
#[inline]
pub fn get_waypoint_distance_along_route(p0: i32, p1: i32) -> f32 {
    invoke(0x789C1B685A4896FA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::IS_MOVE_BLEND_RATIO_RUNNING` — Native ID `0xFE6656C62B279C93` (`corroborated`).
///
/// - FiveM Lua alias: `IsMoveBlendRatioRunning`
/// - C++ signature: `BOOL IS_MOVE_BLEND_RATIO_RUNNING(float p0)`
#[doc(alias = "IS_MOVE_BLEND_RATIO_RUNNING")]
#[doc(alias = "IsMoveBlendRatioRunning")]
#[inline]
pub fn is_move_blend_ratio_running(p0: f32) -> bool {
    invoke(0xFE6656C62B279C93, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_MOVE_BLEND_RATIO_SPRINTING` — Native ID `0x0567EB1DDB5D528B` (`corroborated`).
///
/// - FiveM Lua alias: `IsMoveBlendRatioSprinting`
/// - C++ signature: `BOOL IS_MOVE_BLEND_RATIO_SPRINTING(float p0)`
#[doc(alias = "IS_MOVE_BLEND_RATIO_SPRINTING")]
#[doc(alias = "IsMoveBlendRatioSprinting")]
#[inline]
pub fn is_move_blend_ratio_sprinting(p0: f32) -> bool {
    invoke(0x0567EB1DDB5D528B, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_ACTIVE_IN_SCENARIO` — Native ID `0x7D37D33C55ECA06B` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedActiveInScenario`
/// - C++ signature: `BOOL IS_PED_ACTIVE_IN_SCENARIO(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_ACTIVE_IN_SCENARIO")]
#[doc(alias = "IsPedActiveInScenario")]
#[inline]
pub fn is_ped_active_in_scenario(p0: Entity, p1: bool) -> bool {
    invoke(0x7D37D33C55ECA06B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::IS_PED_BEING_ARRESTED` — Native ID `0xBA0129776F5F60C5` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedBeingArrested`
/// - C++ signature: `int IS_PED_BEING_ARRESTED(Entity p0)`
#[doc(alias = "IS_PED_BEING_ARRESTED")]
#[doc(alias = "IsPedBeingArrested")]
#[inline]
pub fn is_ped_being_arrested(p0: Entity) -> i32 {
    invoke(0xBA0129776F5F60C5, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_CUFFED` — Native ID `0x436EF97A8B1AA64C` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedCuffed`
/// - C++ signature: `BOOL IS_PED_CUFFED(Entity p0)`
#[doc(alias = "IS_PED_CUFFED")]
#[doc(alias = "IsPedCuffed")]
#[inline]
pub fn is_ped_cuffed(p0: Entity) -> bool {
    invoke(0x436EF97A8B1AA64C, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_EXITING_SCENARIO` — Native ID `0xFF376882F3C34D19` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedExitingScenario`
/// - C++ signature: `BOOL IS_PED_EXITING_SCENARIO(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_EXITING_SCENARIO")]
#[doc(alias = "IsPedExitingScenario")]
#[inline]
pub fn is_ped_exiting_scenario(p0: Entity, p1: bool) -> bool {
    invoke(0xFF376882F3C34D19, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::IS_PED_GETTING_UP` — Native ID `0x0D0FF113D58B1E2A` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedGettingUp`
/// - C++ signature: `BOOL IS_PED_GETTING_UP(Entity p0)`
#[doc(alias = "IS_PED_GETTING_UP")]
#[doc(alias = "IsPedGettingUp")]
#[inline]
pub fn is_ped_getting_up(p0: Entity) -> bool {
    invoke(0x0D0FF113D58B1E2A, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_IN_WRITHE` — Native ID `0xD91829BF21492ADE` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInWrithe`
/// - C++ signature: `BOOL IS_PED_IN_WRITHE(Entity p0)`
#[doc(alias = "IS_PED_IN_WRITHE")]
#[doc(alias = "IsPedInWrithe")]
#[inline]
pub fn is_ped_in_writhe(p0: Entity) -> bool {
    invoke(0xD91829BF21492ADE, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_RUNNING` — Native ID `0xE890D75D3AD79003` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedRunning`
/// - C++ signature: `BOOL IS_PED_RUNNING(Entity p0)`
#[doc(alias = "IS_PED_RUNNING")]
#[doc(alias = "IsPedRunning")]
#[inline]
pub fn is_ped_running(p0: Entity) -> bool {
    invoke(0xE890D75D3AD79003, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_RUNNING_TASK_ITEM_INTERACTION` — Native ID `0x0742F4121381B7F0` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedRunningTaskItemInteraction`
/// - C++ signature: `BOOL IS_PED_RUNNING_TASK_ITEM_INTERACTION(Entity p0, BOOL p1)`
#[doc(alias = "IS_PED_RUNNING_TASK_ITEM_INTERACTION")]
#[doc(alias = "IsPedRunningTaskItemInteraction")]
#[inline]
pub fn is_ped_running_task_item_interaction(p0: Entity, p1: bool) -> bool {
    invoke(0x0742F4121381B7F0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::IS_PED_SPRINTING` — Native ID `0xD3F03E97A81BA832` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedSprinting`
/// - C++ signature: `BOOL IS_PED_SPRINTING(Entity p0)`
#[doc(alias = "IS_PED_SPRINTING")]
#[doc(alias = "IsPedSprinting")]
#[inline]
pub fn is_ped_sprinting(p0: Entity) -> bool {
    invoke(0xD3F03E97A81BA832, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_STILL` — Native ID `0x1070FE7F53D6DAC1` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedStill`
/// - C++ signature: `BOOL IS_PED_STILL(Entity p0)`
#[doc(alias = "IS_PED_STILL")]
#[doc(alias = "IsPedStill")]
#[inline]
pub fn is_ped_still(p0: Entity) -> bool {
    invoke(0x1070FE7F53D6DAC1, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_STRAFING` — Native ID `0xD21B81F61BA480DD` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedStrafing`
/// - C++ signature: `BOOL IS_PED_STRAFING(Entity p0)`
#[doc(alias = "IS_PED_STRAFING")]
#[doc(alias = "IsPedStrafing")]
#[inline]
pub fn is_ped_strafing(p0: Entity) -> bool {
    invoke(0xD21B81F61BA480DD, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_PED_WALKING` — Native ID `0xD464F8E521B3E7B4` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedWalking`
/// - C++ signature: `BOOL IS_PED_WALKING(Entity p0)`
#[doc(alias = "IS_PED_WALKING")]
#[doc(alias = "IsPedWalking")]
#[inline]
pub fn is_ped_walking(p0: Entity) -> bool {
    invoke(0xD464F8E521B3E7B4, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::IS_WAYPOINT_PLAYBACK_GOING_ON_FOR_PED` — Native ID `0xC23A649B1FC4C0D2` (`corroborated`).
///
/// - FiveM Lua alias: `IsWaypointPlaybackGoingOnForPed`
/// - C++ signature: `BOOL IS_WAYPOINT_PLAYBACK_GOING_ON_FOR_PED(Entity p0, int p1)`
#[doc(alias = "IS_WAYPOINT_PLAYBACK_GOING_ON_FOR_PED")]
#[doc(alias = "IsWaypointPlaybackGoingOnForPed")]
#[inline]
pub fn is_waypoint_playback_going_on_for_ped(p0: Entity, p1: i32) -> bool {
    invoke(0xC23A649B1FC4C0D2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::IS_WAYPOINT_PLAYBACK_GOING_ON_FOR_VEHICLE` — Native ID `0x15D679730AECB6BC` (`corroborated`).
///
/// - FiveM Lua alias: `IsWaypointPlaybackGoingOnForVehicle`
/// - C++ signature: `BOOL IS_WAYPOINT_PLAYBACK_GOING_ON_FOR_VEHICLE(Entity p0, int p1)`
#[doc(alias = "IS_WAYPOINT_PLAYBACK_GOING_ON_FOR_VEHICLE")]
#[doc(alias = "IsWaypointPlaybackGoingOnForVehicle")]
#[inline]
pub fn is_waypoint_playback_going_on_for_vehicle(p0: Entity, p1: i32) -> bool {
    invoke(0x15D679730AECB6BC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::MAKE_OBJECT_NOT_CARRIABLE` — Native ID `0xD6F67CB29840312D` (`corroborated`).
///
/// - FiveM Lua alias: `MakeObjectNotCarriable`
/// - C++ signature: `void MAKE_OBJECT_NOT_CARRIABLE(Entity p0)`
#[doc(alias = "MAKE_OBJECT_NOT_CARRIABLE")]
#[doc(alias = "MakeObjectNotCarriable")]
#[inline]
pub fn make_object_not_carriable(p0: Entity) {
    invoke(0xD6F67CB29840312D, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::OPEN_SEQUENCE_TASK` — Native ID `0xD9461ED4177AB5BC` (`corroborated`).
///
/// - FiveM Lua alias: `OpenSequenceTask`
/// - C++ signature: `void OPEN_SEQUENCE_TASK(Any p0)`
#[doc(alias = "OPEN_SEQUENCE_TASK")]
#[doc(alias = "OpenSequenceTask")]
#[inline]
pub fn open_sequence_task(p0: Any) {
    invoke(0xD9461ED4177AB5BC, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::PED_HAS_USE_SCENARIO_TASK` — Native ID `0x37863328D6A1C331` (`corroborated`).
///
/// - FiveM Lua alias: `PedHasUseScenarioTask`
/// - C++ signature: `BOOL PED_HAS_USE_SCENARIO_TASK(Entity p0)`
#[doc(alias = "PED_HAS_USE_SCENARIO_TASK")]
#[doc(alias = "PedHasUseScenarioTask")]
#[inline]
pub fn ped_has_use_scenario_task(p0: Entity) -> bool {
    invoke(0x37863328D6A1C331, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::PLAY_ENTITY_SCRIPTED_ANIM` — Native ID `0xB818030E885E113A` (`corroborated`).
///
/// - FiveM Lua alias: `PlayEntityScriptedAnim`
/// - C++ signature: `void PLAY_ENTITY_SCRIPTED_ANIM(Entity p0, Any p1)`
#[doc(alias = "PLAY_ENTITY_SCRIPTED_ANIM")]
#[doc(alias = "PlayEntityScriptedAnim")]
#[inline]
pub fn play_entity_scripted_anim(p0: Entity, p1: Any) {
    invoke(0xB818030E885E113A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::REMOVE_COVER_POINT` — Native ID `0xC276E8EA51D7836D` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveCoverPoint`
/// - C++ signature: `void REMOVE_COVER_POINT(int p0)`
#[doc(alias = "REMOVE_COVER_POINT")]
#[doc(alias = "RemoveCoverPoint")]
#[inline]
pub fn remove_cover_point(p0: i32) {
    invoke(0xC276E8EA51D7836D, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::REMOVE_WAYPOINT_RECORDING` — Native ID `0x5E3DA23700E474B5` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveWaypointRecording`
/// - C++ signature: `void REMOVE_WAYPOINT_RECORDING(int p0)`
#[doc(alias = "REMOVE_WAYPOINT_RECORDING")]
#[doc(alias = "RemoveWaypointRecording")]
#[inline]
pub fn remove_waypoint_recording(p0: i32) {
    invoke(0x5E3DA23700E474B5, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::REQUEST_WAYPOINT_RECORDING` — Native ID `0x4D84A86D611049D1` (`corroborated`).
///
/// - FiveM Lua alias: `RequestWaypointRecording`
/// - C++ signature: `void REQUEST_WAYPOINT_RECORDING(int p0)`
#[doc(alias = "REQUEST_WAYPOINT_RECORDING")]
#[doc(alias = "RequestWaypointRecording")]
#[inline]
pub fn request_waypoint_recording(p0: i32) {
    invoke(0x4D84A86D611049D1, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::SET_DRIVE_TASK_CRUISE_SPEED` — Native ID `0x82CE26F7A3647B42` (`corroborated`).
///
/// - FiveM Lua alias: `SetDriveTaskCruiseSpeed`
/// - C++ signature: `void SET_DRIVE_TASK_CRUISE_SPEED(Entity p0, float p1)`
#[doc(alias = "SET_DRIVE_TASK_CRUISE_SPEED")]
#[doc(alias = "SetDriveTaskCruiseSpeed")]
#[inline]
pub fn set_drive_task_cruise_speed(p0: Entity, p1: f32) {
    invoke(0x82CE26F7A3647B42, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::SET_DRIVE_TASK_DRIVING_STYLE` — Native ID `0x827750982531E41C` (`corroborated`).
///
/// - FiveM Lua alias: `SetDriveTaskDrivingStyle`
/// - C++ signature: `void SET_DRIVE_TASK_DRIVING_STYLE(Entity p0, Hash p1)`
#[doc(alias = "SET_DRIVE_TASK_DRIVING_STYLE")]
#[doc(alias = "SetDriveTaskDrivingStyle")]
#[inline]
pub fn set_drive_task_driving_style(p0: Entity, p1: Hash) {
    invoke(0x827750982531E41C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::SET_DRIVE_TASK_MAX_CRUISE_SPEED` — Native ID `0x460F48B9BFB5A556` (`corroborated`).
///
/// - FiveM Lua alias: `SetDriveTaskMaxCruiseSpeed`
/// - C++ signature: `void SET_DRIVE_TASK_MAX_CRUISE_SPEED(Entity p0, float p1)`
#[doc(alias = "SET_DRIVE_TASK_MAX_CRUISE_SPEED")]
#[doc(alias = "SetDriveTaskMaxCruiseSpeed")]
#[inline]
pub fn set_drive_task_max_cruise_speed(p0: Entity, p1: f32) {
    invoke(0x460F48B9BFB5A556, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::SET_MOUNTED_WEAPON_TARGET` — Native ID `0xD392D44633276DE6` (`corroborated`).
///
/// - FiveM Lua alias: `SetMountedWeaponTarget`
/// - C++ signature: `void SET_MOUNTED_WEAPON_TARGET(Entity p0, Entity p1, Entity p2, Vector3 p3)`
#[doc(alias = "SET_MOUNTED_WEAPON_TARGET")]
#[doc(alias = "SetMountedWeaponTarget")]
#[inline]
pub fn set_mounted_weapon_target(p0: Entity, p1: Entity, p2: Entity, p3: Vector3) {
    invoke(0xD392D44633276DE6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::SET_NEXT_DESIRED_MOVE_STATE` — Native ID `0xF8608BD96BB7A1E7` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetNextDesiredMoveState`
/// - C++ signature: `void SET_NEXT_DESIRED_MOVE_STATE(Entity p0, float p1)`
#[doc(alias = "SET_NEXT_DESIRED_MOVE_STATE")]
#[doc(alias = "SetNextDesiredMoveState")]
#[inline]
pub fn set_next_desired_move_state(p0: Entity, p1: f32) {
    invoke(0xF8608BD96BB7A1E7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::SET_PED_DESIRED_MOVE_BLEND_RATIO` — Native ID `0x8E96ED3AE167D537` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedDesiredMoveBlendRatio`
/// - C++ signature: `void SET_PED_DESIRED_MOVE_BLEND_RATIO(Entity p0, float p1)`
#[doc(alias = "SET_PED_DESIRED_MOVE_BLEND_RATIO")]
#[doc(alias = "SetPedDesiredMoveBlendRatio")]
#[inline]
pub fn set_ped_desired_move_blend_ratio(p0: Entity, p1: f32) {
    invoke(0x8E96ED3AE167D537, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::SET_SEQUENCE_TO_REPEAT` — Native ID `0x5BE1B518A738F30C` (`corroborated`).
///
/// - FiveM Lua alias: `SetSequenceToRepeat`
/// - C++ signature: `void SET_SEQUENCE_TO_REPEAT(int p0, int p1)`
#[doc(alias = "SET_SEQUENCE_TO_REPEAT")]
#[doc(alias = "SetSequenceToRepeat")]
#[inline]
pub fn set_sequence_to_repeat(p0: i32, p1: i32) {
    invoke(0x5BE1B518A738F30C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::SET_TASK_VEHICLE_CHASE_BEHAVIOR_FLAG` — Native ID `0xC9F2CE183399A553` (`corroborated`).
///
/// - FiveM Lua alias: `SetTaskVehicleChaseBehaviorFlag`
/// - C++ signature: `void SET_TASK_VEHICLE_CHASE_BEHAVIOR_FLAG(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_TASK_VEHICLE_CHASE_BEHAVIOR_FLAG")]
#[doc(alias = "SetTaskVehicleChaseBehaviorFlag")]
#[inline]
pub fn set_task_vehicle_chase_behavior_flag(p0: Entity, p1: i32, p2: bool) {
    invoke(0xC9F2CE183399A553, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::SET_TASK_VEHICLE_CHASE_IDEAL_PURSUIT_DISTANCE` — Native ID `0x5341B1229C649BD0` (`corroborated`).
///
/// - FiveM Lua alias: `SetTaskVehicleChaseIdealPursuitDistance`
/// - C++ signature: `void SET_TASK_VEHICLE_CHASE_IDEAL_PURSUIT_DISTANCE(Entity p0, float p1)`
#[doc(alias = "SET_TASK_VEHICLE_CHASE_IDEAL_PURSUIT_DISTANCE")]
#[doc(alias = "SetTaskVehicleChaseIdealPursuitDistance")]
#[inline]
pub fn set_task_vehicle_chase_ideal_pursuit_distance(p0: Entity, p1: f32) {
    invoke(0x5341B1229C649BD0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::STOP_ANIM_PLAYBACK` — Native ID `0x2DC73A2E11F7366D` (`corroborated`).
///
/// - FiveM Lua alias: `StopAnimPlayback`
/// - C++ signature: `void STOP_ANIM_PLAYBACK(Entity p0, int p1, BOOL p2)`
#[doc(alias = "STOP_ANIM_PLAYBACK")]
#[doc(alias = "StopAnimPlayback")]
#[inline]
pub fn stop_anim_playback(p0: Entity, p1: i32, p2: bool) {
    invoke(0x2DC73A2E11F7366D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::STOP_ANIM_TASK` — Native ID `0x2BF15FF56800C95E` (`corroborated`).
///
/// - FiveM Lua alias: `StopAnimTask`
/// - C++ signature: `void STOP_ANIM_TASK(Entity p0, int p1, int p2, float p3)`
#[doc(alias = "STOP_ANIM_TASK")]
#[doc(alias = "StopAnimTask")]
#[inline]
pub fn stop_anim_task(p0: Entity, p1: i32, p2: i32, p3: f32) {
    invoke(0x2BF15FF56800C95E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_ACHIEVE_HEADING` — Native ID `0x6780E0C26C46C5C8` (`corroborated`).
///
/// - FiveM Lua alias: `TaskAchieveHeading`
/// - C++ signature: `void TASK_ACHIEVE_HEADING(Entity p0, float p1, int p2)`
#[doc(alias = "TASK_ACHIEVE_HEADING")]
#[doc(alias = "TaskAchieveHeading")]
#[inline]
pub fn task_achieve_heading(p0: Entity, p1: f32, p2: i32) {
    invoke(0x6780E0C26C46C5C8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_ANIMAL_ALERTED` — Native ID `0xD0373A9A68626CC8` (`corroborated`).
///
/// - FiveM Lua alias: `TaskAnimalAlerted`
/// - C++ signature: `void TASK_ANIMAL_ALERTED(Entity p0, Entity p1, int p2)`
#[doc(alias = "TASK_ANIMAL_ALERTED")]
#[doc(alias = "TaskAnimalAlerted")]
#[inline]
pub fn task_animal_alerted(p0: Entity, p1: Entity, p2: i32) {
    invoke(0xD0373A9A68626CC8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_ANIMAL_UNALERTED` — Native ID `0xA301E31ADE02065D` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `TaskAnimalUnalerted`
/// - C++ signature: `void TASK_ANIMAL_UNALERTED(Entity p0, int p1, int p2, BOOL p3, BOOL p4)`
#[doc(alias = "TASK_ANIMAL_UNALERTED")]
#[doc(alias = "TaskAnimalUnalerted")]
#[inline]
pub fn task_animal_unalerted(p0: Entity, p1: i32, p2: i32, p3: bool, p4: bool) {
    invoke(0xA301E31ADE02065D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_ARREST_PED` — Native ID `0xE87A8D4E0C465875` (`corroborated`).
///
/// - FiveM Lua alias: `TaskArrestPed`
/// - C++ signature: `void TASK_ARREST_PED(Entity p0, Entity p1)`
#[doc(alias = "TASK_ARREST_PED")]
#[doc(alias = "TaskArrestPed")]
#[inline]
pub fn task_arrest_ped(p0: Entity, p1: Entity) {
    invoke(0xE87A8D4E0C465875, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_BARK` — Native ID `0xC94D0C0D7C403E07` (`corroborated`).
///
/// - FiveM Lua alias: `TaskBark`
/// - C++ signature: `void TASK_BARK(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "TASK_BARK")]
#[doc(alias = "TaskBark")]
#[inline]
pub fn task_bark(p0: Entity, p1: Entity, p2: bool) {
    invoke(0xC94D0C0D7C403E07, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_BOAT_MISSION` — Native ID `0xED8319C0EA379FEC` (`corroborated`).
///
/// - FiveM Lua alias: `TaskBoatMission`
/// - C++ signature: `void TASK_BOAT_MISSION(Entity p0, Entity p1, Entity p2, Entity p3, Vector3 p4, int p5, float p6, Hash p7, float p8, int p9)`
#[doc(alias = "TASK_BOAT_MISSION")]
#[doc(alias = "TaskBoatMission")]
#[inline]
pub fn task_boat_mission(p0: Entity, p1: Entity, p2: Entity, p3: Entity, p4: Vector3, p5: i32, p6: f32, p7: Hash, p8: f32, p9: i32) {
    invoke(0xED8319C0EA379FEC, |args| {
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

/// `TASK::TASK_CARRIABLE` — Native ID `0x0CA3380A0F4B08A6` (`corroborated`).
///
/// - FiveM Lua alias: `TaskCarriable`
/// - C++ signature: `void TASK_CARRIABLE(Entity p0, Hash p1, Entity p2, Hash p3, int p4)`
#[doc(alias = "TASK_CARRIABLE")]
#[doc(alias = "TaskCarriable")]
#[inline]
pub fn task_carriable(p0: Entity, p1: Hash, p2: Entity, p3: Hash, p4: i32) {
    invoke(0x0CA3380A0F4B08A6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_CLEAR_DEFENSIVE_AREA` — Native ID `0xCE2E6E826A593B95` (`corroborated`).
///
/// - FiveM Lua alias: `TaskClearDefensiveArea`
/// - C++ signature: `void TASK_CLEAR_DEFENSIVE_AREA(Entity p0)`
#[doc(alias = "TASK_CLEAR_DEFENSIVE_AREA")]
#[doc(alias = "TaskClearDefensiveArea")]
#[inline]
pub fn task_clear_defensive_area(p0: Entity) {
    invoke(0xCE2E6E826A593B95, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::TASK_CLEAR_LOOK_AT` — Native ID `0x4E646976F07FB0E2` (`corroborated`).
///
/// - FiveM Lua alias: `TaskClearLookAt`
/// - C++ signature: `void TASK_CLEAR_LOOK_AT(Entity p0)`
#[doc(alias = "TASK_CLEAR_LOOK_AT")]
#[doc(alias = "TaskClearLookAt")]
#[inline]
pub fn task_clear_look_at(p0: Entity) {
    invoke(0x4E646976F07FB0E2, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::TASK_CLIMB` — Native ID `0xBCAEED0E7626033D` (`corroborated`).
///
/// - FiveM Lua alias: `TaskClimb`
/// - C++ signature: `void TASK_CLIMB(Entity p0, BOOL p1)`
#[doc(alias = "TASK_CLIMB")]
#[doc(alias = "TaskClimb")]
#[inline]
pub fn task_climb(p0: Entity, p1: bool) {
    invoke(0xBCAEED0E7626033D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_CLIMB_LADDER` — Native ID `0xD7A5C7EB49367806` (`corroborated`).
///
/// - FiveM Lua alias: `TaskClimbLadder`
/// - C++ signature: `void TASK_CLIMB_LADDER(Entity p0, float p1, BOOL p2, BOOL p3, float p4, BOOL p5, Vector3 p6)`
#[doc(alias = "TASK_CLIMB_LADDER")]
#[doc(alias = "TaskClimbLadder")]
#[inline]
pub fn task_climb_ladder(p0: Entity, p1: f32, p2: bool, p3: bool, p4: f32, p5: bool, p6: Vector3) {
    invoke(0xD7A5C7EB49367806, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_COMBAT_ANIMAL_CHARGE_PED` — Native ID `0x30660C9711C55BEB` (`corroborated`).
///
/// - FiveM Lua alias: `TaskCombatAnimalChargePed`
/// - C++ signature: `void TASK_COMBAT_ANIMAL_CHARGE_PED(Entity p0, Entity p1, Any p2, BOOL p3)`
#[doc(alias = "TASK_COMBAT_ANIMAL_CHARGE_PED")]
#[doc(alias = "TaskCombatAnimalChargePed")]
#[inline]
pub fn task_combat_animal_charge_ped(p0: Entity, p1: Entity, p2: Any, p3: bool) {
    invoke(0x30660C9711C55BEB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_COMBAT_ANIMAL_WARN` — Native ID `0x8499F169069F0C2A` (`corroborated`).
///
/// - FiveM Lua alias: `TaskCombatAnimalWarn`
/// - C++ signature: `void TASK_COMBAT_ANIMAL_WARN(Entity p0, Entity p1, int p2)`
#[doc(alias = "TASK_COMBAT_ANIMAL_WARN")]
#[doc(alias = "TaskCombatAnimalWarn")]
#[inline]
pub fn task_combat_animal_warn(p0: Entity, p1: Entity, p2: i32) {
    invoke(0x8499F169069F0C2A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_COMBAT_HATED_TARGETS` — Native ID `0x5D642A687E7D4A9E` (`corroborated`).
///
/// - FiveM Lua alias: `TaskCombatHatedTargets`
/// - C++ signature: `void TASK_COMBAT_HATED_TARGETS(Entity p0, Vector3 p1, float p2, int p3, int p4, int p5, int p6, float p7)`
#[doc(alias = "TASK_COMBAT_HATED_TARGETS")]
#[doc(alias = "TaskCombatHatedTargets")]
#[inline]
pub fn task_combat_hated_targets(p0: Entity, p1: Vector3, p2: f32, p3: i32, p4: i32, p5: i32, p6: i32, p7: f32) {
    invoke(0x5D642A687E7D4A9E, |args| {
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

/// `TASK::TASK_COMBAT_PED` — Native ID `0xF8453B7B0E991B7B` (`corroborated`).
///
/// - FiveM Lua alias: `TaskCombatPed`
/// - C++ signature: `void TASK_COMBAT_PED(Entity p0, Entity p1, Hash p2, int p3, int p4, int p5)`
#[doc(alias = "TASK_COMBAT_PED")]
#[doc(alias = "TaskCombatPed")]
#[inline]
pub fn task_combat_ped(p0: Entity, p1: Entity, p2: Hash, p3: i32, p4: i32, p5: i32) {
    invoke(0xF8453B7B0E991B7B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::TASK_CONFRONT` — Native ID `0x20A33A96C5D5DF8E` (`corroborated`).
///
/// - FiveM Lua alias: `TaskConfront`
/// - C++ signature: `BOOL TASK_CONFRONT(Entity p0, int p1)`
#[doc(alias = "TASK_CONFRONT")]
#[doc(alias = "TaskConfront")]
#[inline]
pub fn task_confront(p0: Entity, p1: i32) -> bool {
    invoke(0x20A33A96C5D5DF8E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_COWER` — Native ID `0x716F71EAC14E0161` (`corroborated`).
///
/// - FiveM Lua alias: `TaskCower`
/// - C++ signature: `void TASK_COWER(Entity p0, int p1, Entity p2, int p3)`
#[doc(alias = "TASK_COWER")]
#[doc(alias = "TaskCower")]
#[inline]
pub fn task_cower(p0: Entity, p1: i32, p2: Entity, p3: i32) {
    invoke(0x716F71EAC14E0161, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_DRIVE_BY` — Native ID `0xD88C5E8ED0750F17` (`corroborated`).
///
/// - FiveM Lua alias: `TaskDriveBy`
/// - C++ signature: `void TASK_DRIVE_BY(Entity p0, Entity p1, Entity p2, Vector3 p3, float p4, int p5, BOOL p6, Hash p7)`
#[doc(alias = "TASK_DRIVE_BY")]
#[doc(alias = "TaskDriveBy")]
#[inline]
pub fn task_drive_by(p0: Entity, p1: Entity, p2: Entity, p3: Vector3, p4: f32, p5: i32, p6: bool, p7: Hash) {
    invoke(0xD88C5E8ED0750F17, |args| {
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

/// `TASK::TASK_DUCK` — Native ID `0x679453DC5EB4A040` (`corroborated`).
///
/// - FiveM Lua alias: `TaskDuck`
/// - C++ signature: `void TASK_DUCK(Entity p0, int p1)`
#[doc(alias = "TASK_DUCK")]
#[doc(alias = "TaskDuck")]
#[inline]
pub fn task_duck(p0: Entity, p1: i32) {
    invoke(0x679453DC5EB4A040, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_ENTER_ANIM_SCENE` — Native ID `0xF9BD99BB3DCD64FD` (`corroborated`).
///
/// - FiveM Lua alias: `TaskEnterAnimScene`
/// - C++ signature: `Any TASK_ENTER_ANIM_SCENE(Entity p0, int p1)`
#[doc(alias = "TASK_ENTER_ANIM_SCENE")]
#[doc(alias = "TaskEnterAnimScene")]
#[inline]
pub fn task_enter_anim_scene(p0: Entity, p1: i32) -> Any {
    invoke(0xF9BD99BB3DCD64FD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_ENTER_VEHICLE` — Native ID `0xB92F63573DF1AF55` (`corroborated`).
///
/// - FiveM Lua alias: `TaskEnterVehicle`
/// - C++ signature: `void TASK_ENTER_VEHICLE(Entity p0, Entity p1, int p2, int p3, float p4, int p5)`
#[doc(alias = "TASK_ENTER_VEHICLE")]
#[doc(alias = "TaskEnterVehicle")]
#[inline]
pub fn task_enter_vehicle(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: f32, p5: i32) {
    invoke(0xB92F63573DF1AF55, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::TASK_EVASIVE_ANIM` — Native ID `0xE43164F7A0DD6D91` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `TaskEvasiveAnim`
/// - C++ signature: `void TASK_EVASIVE_ANIM(Entity p0, Entity p1, int p2)`
#[doc(alias = "TASK_EVASIVE_ANIM")]
#[doc(alias = "TaskEvasiveAnim")]
#[inline]
pub fn task_evasive_anim(p0: Entity, p1: Entity, p2: i32) {
    invoke(0xE43164F7A0DD6D91, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_EVERYONE_LEAVE_VEHICLE` — Native ID `0x4B46DD8D806C96E5` (`corroborated`).
///
/// - FiveM Lua alias: `TaskEveryoneLeaveVehicle`
/// - C++ signature: `void TASK_EVERYONE_LEAVE_VEHICLE(Entity p0, BOOL p1)`
#[doc(alias = "TASK_EVERYONE_LEAVE_VEHICLE")]
#[doc(alias = "TaskEveryoneLeaveVehicle")]
#[inline]
pub fn task_everyone_leave_vehicle(p0: Entity, p1: bool) {
    invoke(0x4B46DD8D806C96E5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_FLEE_COORD` — Native ID `0x40B49B1BA7BD7DB7` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFleeCoord`
/// - C++ signature: `void TASK_FLEE_COORD(Entity p0, Vector3 p1, int p2, int p3)`
#[doc(alias = "TASK_FLEE_COORD")]
#[doc(alias = "TaskFleeCoord")]
#[inline]
pub fn task_flee_coord(p0: Entity, p1: Vector3, p2: i32, p3: i32) {
    invoke(0x40B49B1BA7BD7DB7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_FLEE_COORD_VIA` — Native ID `0x82DA150AC6F1F496` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFleeCoordVia`
/// - C++ signature: `void TASK_FLEE_COORD_VIA(Entity p0, Vector3 p1, Vector3 p2, int p3, Any p4)`
#[doc(alias = "TASK_FLEE_COORD_VIA")]
#[doc(alias = "TaskFleeCoordVia")]
#[inline]
pub fn task_flee_coord_via(p0: Entity, p1: Vector3, p2: Vector3, p3: i32, p4: Any) {
    invoke(0x82DA150AC6F1F496, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_FLEE_PED` — Native ID `0x9202831602BAE8A5` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFleePed`
/// - C++ signature: `void TASK_FLEE_PED(Entity p0, Entity p1, int p2, int p3)`
#[doc(alias = "TASK_FLEE_PED")]
#[doc(alias = "TaskFleePed")]
#[inline]
pub fn task_flee_ped(p0: Entity, p1: Entity, p2: i32, p3: i32) {
    invoke(0x9202831602BAE8A5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_FLEE_PED_VIA` — Native ID `0xEF1B30E2A7FD1F06` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFleePedVia`
/// - C++ signature: `void TASK_FLEE_PED_VIA(Entity p0, Entity p1, Vector3 p2, int p3, Any p4)`
#[doc(alias = "TASK_FLEE_PED_VIA")]
#[doc(alias = "TaskFleePedVia")]
#[inline]
pub fn task_flee_ped_via(p0: Entity, p1: Entity, p2: Vector3, p3: i32, p4: Any) {
    invoke(0xEF1B30E2A7FD1F06, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_FLYING_CIRCLE` — Native ID `0x404713338D66876C` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFlyingCircle`
/// - C++ signature: `void TASK_FLYING_CIRCLE(Entity p0, float p1, Vector3 p2, float p3, float p4)`
#[doc(alias = "TASK_FLYING_CIRCLE")]
#[doc(alias = "TaskFlyingCircle")]
#[inline]
pub fn task_flying_circle(p0: Entity, p1: f32, p2: Vector3, p3: f32, p4: f32) {
    invoke(0x404713338D66876C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_FLY_AWAY` — Native ID `0xA5C3D6831795AC84` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFlyAway`
/// - C++ signature: `void TASK_FLY_AWAY(Entity p0, Entity p1)`
#[doc(alias = "TASK_FLY_AWAY")]
#[doc(alias = "TaskFlyAway")]
#[inline]
pub fn task_fly_away(p0: Entity, p1: Entity) {
    invoke(0xA5C3D6831795AC84, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_FLY_TO_COORD` — Native ID `0x6258DFBD29303D2A` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFlyToCoord`
/// - C++ signature: `void TASK_FLY_TO_COORD(Entity p0, float p1, Vector3 p2, BOOL p3, BOOL p4)`
#[doc(alias = "TASK_FLY_TO_COORD")]
#[doc(alias = "TaskFlyToCoord")]
#[inline]
pub fn task_fly_to_coord(p0: Entity, p1: f32, p2: Vector3, p3: bool, p4: bool) {
    invoke(0x6258DFBD29303D2A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_FOLLOW_NAV_MESH_TO_COORD` — Native ID `0xB1BB46ECEA2C5862` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFollowNavMeshToCoord`
/// - C++ signature: `void TASK_FOLLOW_NAV_MESH_TO_COORD(Entity p0, float p1)`
#[doc(alias = "TASK_FOLLOW_NAV_MESH_TO_COORD")]
#[doc(alias = "TaskFollowNavMeshToCoord")]
#[inline]
pub fn task_follow_nav_mesh_to_coord(p0: Entity, p1: f32) {
    invoke(0xB1BB46ECEA2C5862, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_FOLLOW_PAVEMENT_TO_COORD` — Native ID `0xB18F2271E4EB8ABE` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFollowPavementToCoord`
/// - C++ signature: `void TASK_FOLLOW_PAVEMENT_TO_COORD(Entity p0, Any p1, Any p2, Any p3, Any p4)`
#[doc(alias = "TASK_FOLLOW_PAVEMENT_TO_COORD")]
#[doc(alias = "TaskFollowPavementToCoord")]
#[inline]
pub fn task_follow_pavement_to_coord(p0: Entity, p1: Any, p2: Any, p3: Any, p4: Any) {
    invoke(0xB18F2271E4EB8ABE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_FOLLOW_POINT_ROUTE` — Native ID `0x11DECFABEA00D8D0` (`inferred-medium`).
///
/// - FiveM Lua alias: `TaskFollowPointRoute`
/// - C++ signature: `void TASK_FOLLOW_POINT_ROUTE(Entity p0, Entity p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7)`
#[doc(alias = "TASK_FOLLOW_POINT_ROUTE")]
#[doc(alias = "TaskFollowPointRoute")]
#[inline]
pub fn task_follow_point_route(p0: Entity, p1: Entity, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any) {
    invoke(0x11DECFABEA00D8D0, |args| {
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

/// `TASK::TASK_FOLLOW_TO_OFFSET_OF_ENTITY` — Native ID `0xCA847381CFB51BD1` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFollowToOffsetOfEntity`
/// - C++ signature: `void TASK_FOLLOW_TO_OFFSET_OF_ENTITY(Entity p0, Entity p1, Vector3 p2, float p3, int p4, float p5, BOOL p6, BOOL p7, BOOL p8, BOOL p9, BOOL p10)`
#[doc(alias = "TASK_FOLLOW_TO_OFFSET_OF_ENTITY")]
#[doc(alias = "TaskFollowToOffsetOfEntity")]
#[inline]
pub fn task_follow_to_offset_of_entity(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: i32, p5: f32, p6: bool, p7: bool, p8: bool, p9: bool, p10: bool) {
    invoke(0xCA847381CFB51BD1, |args| {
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

/// `TASK::TASK_FOLLOW_WAYPOINT_RECORDING_ADVANCED` — Native ID `0x3E6435ADF303EC14` (`corroborated`).
///
/// - FiveM Lua alias: `TaskFollowWaypointRecordingAdvanced`
/// - C++ signature: `void TASK_FOLLOW_WAYPOINT_RECORDING_ADVANCED(Entity p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12)`
#[doc(alias = "TASK_FOLLOW_WAYPOINT_RECORDING_ADVANCED")]
#[doc(alias = "TaskFollowWaypointRecordingAdvanced")]
#[inline]
pub fn task_follow_waypoint_recording_advanced(p0: Entity, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any) {
    invoke(0x3E6435ADF303EC14, |args| {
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

/// `TASK::TASK_FORCE_MOTION_STATE` — Native ID `0x0010E854B0FA91E5` (`corroborated`).
///
/// - FiveM Lua alias: `TaskForceMotionState`
/// - C++ signature: `void TASK_FORCE_MOTION_STATE(Entity p0, Hash p1, BOOL p2)`
#[doc(alias = "TASK_FORCE_MOTION_STATE")]
#[doc(alias = "TaskForceMotionState")]
#[inline]
pub fn task_force_motion_state(p0: Entity, p1: Hash, p2: bool) {
    invoke(0x0010E854B0FA91E5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_GOTO_ENTITY_OFFSET` — Native ID `0x021421D81C64B00B` (`inferred-medium`).
///
/// - FiveM Lua alias: `TaskGotoEntityOffset`
/// - C++ signature: `void TASK_GOTO_ENTITY_OFFSET(Entity p0, Entity p1, int p2, float p3, float p4, float p5, int p6)`
#[doc(alias = "TASK_GOTO_ENTITY_OFFSET")]
#[doc(alias = "TaskGotoEntityOffset")]
#[inline]
pub fn task_goto_entity_offset(p0: Entity, p1: Entity, p2: i32, p3: f32, p4: f32, p5: f32, p6: i32) {
    invoke(0x021421D81C64B00B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_GO_STRAIGHT_TO_COORD` — Native ID `0xB0E190742894A84B` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGoStraightToCoord`
/// - C++ signature: `void TASK_GO_STRAIGHT_TO_COORD(Entity p0, float p1, float p2, float p3, float p4, Any p5, int p6, Any p7, float p8, float p9, int p10)`
#[doc(alias = "TASK_GO_STRAIGHT_TO_COORD")]
#[doc(alias = "TaskGoStraightToCoord")]
#[inline]
pub fn task_go_straight_to_coord(p0: Entity, p1: f32, p2: f32, p3: f32, p4: f32, p5: Any, p6: i32, p7: Any, p8: f32, p9: f32, p10: i32) {
    invoke(0xB0E190742894A84B, |args| {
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

/// `TASK::TASK_GO_STRAIGHT_TO_COORD_RELATIVE_TO_ENTITY` — Native ID `0x1FBF2ED19E1C9F48` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGoStraightToCoordRelativeToEntity`
/// - C++ signature: `void TASK_GO_STRAIGHT_TO_COORD_RELATIVE_TO_ENTITY(Entity p0, Entity p1, Vector3 p2, float p3, int p4, int p5)`
#[doc(alias = "TASK_GO_STRAIGHT_TO_COORD_RELATIVE_TO_ENTITY")]
#[doc(alias = "TaskGoStraightToCoordRelativeToEntity")]
#[inline]
pub fn task_go_straight_to_coord_relative_to_entity(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: i32, p5: i32) {
    invoke(0x1FBF2ED19E1C9F48, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::TASK_GO_TO_COORD_AND_AIM_AT_HATED_ENTITIES_NEAR_COORD` — Native ID `0xE14CCE035AAAB87F` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGoToCoordAndAimAtHatedEntitiesNearCoord`
/// - C++ signature: `void TASK_GO_TO_COORD_AND_AIM_AT_HATED_ENTITIES_NEAR_COORD(Entity p0, Vector3 p1, Vector3 p2, float p3, float p4, int p5, int p6, Hash p7)`
#[doc(alias = "TASK_GO_TO_COORD_AND_AIM_AT_HATED_ENTITIES_NEAR_COORD")]
#[doc(alias = "TaskGoToCoordAndAimAtHatedEntitiesNearCoord")]
#[inline]
pub fn task_go_to_coord_and_aim_at_hated_entities_near_coord(p0: Entity, p1: Vector3, p2: Vector3, p3: f32, p4: f32, p5: i32, p6: i32, p7: Hash) {
    invoke(0xE14CCE035AAAB87F, |args| {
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

/// `TASK::TASK_GO_TO_COORD_ANY_MEANS` — Native ID `0x8705C177A43BB734` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGoToCoordAnyMeans`
/// - C++ signature: `void TASK_GO_TO_COORD_ANY_MEANS(Entity p0, Vector3 p1, float p2, Entity p3, BOOL p4, Hash p5, float p6)`
#[doc(alias = "TASK_GO_TO_COORD_ANY_MEANS")]
#[doc(alias = "TaskGoToCoordAnyMeans")]
#[inline]
pub fn task_go_to_coord_any_means(p0: Entity, p1: Vector3, p2: f32, p3: Entity, p4: bool, p5: Hash, p6: f32) {
    invoke(0x8705C177A43BB734, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_GO_TO_COORD_ANY_MEANS_EXTRA_PARAMS` — Native ID `0x3024E436E22BA061` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGoToCoordAnyMeansExtraParams`
/// - C++ signature: `void TASK_GO_TO_COORD_ANY_MEANS_EXTRA_PARAMS(Entity p0, Vector3 p1, float p2, Entity p3, BOOL p4, Hash p5, float p6, float p7, float p8, int p9, float p10)`
#[doc(alias = "TASK_GO_TO_COORD_ANY_MEANS_EXTRA_PARAMS")]
#[doc(alias = "TaskGoToCoordAnyMeansExtraParams")]
#[inline]
pub fn task_go_to_coord_any_means_extra_params(p0: Entity, p1: Vector3, p2: f32, p3: Entity, p4: bool, p5: Hash, p6: f32, p7: f32, p8: f32, p9: i32, p10: f32) {
    invoke(0x3024E436E22BA061, |args| {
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

/// `TASK::TASK_GO_TO_COORD_ANY_MEANS_EXTRA_PARAMS_WITH_CRUISE_SPEED` — Native ID `0xACE584FD471329E0` (`inferred-high`).
///
/// - FiveM Lua alias: `TaskGoToCoordAnyMeansExtraParamsWithCruiseSpeed`
/// - C++ signature: `void TASK_GO_TO_COORD_ANY_MEANS_EXTRA_PARAMS_WITH_CRUISE_SPEED(Entity p0, Vector3 p1, float p2, Entity p3, BOOL p4, Hash p5, float p6, float p7, float p8, int p9, float p10, float p11, Any p12)`
#[doc(alias = "TASK_GO_TO_COORD_ANY_MEANS_EXTRA_PARAMS_WITH_CRUISE_SPEED")]
#[doc(alias = "TaskGoToCoordAnyMeansExtraParamsWithCruiseSpeed")]
#[inline]
pub fn task_go_to_coord_any_means_extra_params_with_cruise_speed(p0: Entity, p1: Vector3, p2: f32, p3: Entity, p4: bool, p5: Hash, p6: f32, p7: f32, p8: f32, p9: i32, p10: f32, p11: f32, p12: Any) {
    invoke(0xACE584FD471329E0, |args| {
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

/// `TASK::TASK_GO_TO_COORD_WHILE_AIMING_AT_COORD` — Native ID `0xC7A4753FEECEA54C` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGoToCoordWhileAimingAtCoord`
/// - C++ signature: `void TASK_GO_TO_COORD_WHILE_AIMING_AT_COORD(Entity p0, Vector3 p1, Vector3 p2, float p3, float p4, int p5, int p6, Hash p7, Entity p8)`
#[doc(alias = "TASK_GO_TO_COORD_WHILE_AIMING_AT_COORD")]
#[doc(alias = "TaskGoToCoordWhileAimingAtCoord")]
#[inline]
pub fn task_go_to_coord_while_aiming_at_coord(p0: Entity, p1: Vector3, p2: Vector3, p3: f32, p4: f32, p5: i32, p6: i32, p7: Hash, p8: Entity) {
    invoke(0xC7A4753FEECEA54C, |args| {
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

/// `TASK::TASK_GO_TO_ENTITY` — Native ID `0x14F2E77D95F8EDBA` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGoToEntity`
/// - C++ signature: `void TASK_GO_TO_ENTITY(Entity p0, Entity p1, int p2, float p3, float p4)`
#[doc(alias = "TASK_GO_TO_ENTITY")]
#[doc(alias = "TaskGoToEntity")]
#[inline]
pub fn task_go_to_entity(p0: Entity, p1: Entity, p2: i32, p3: f32, p4: f32) {
    invoke(0x14F2E77D95F8EDBA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_GO_TO_ENTITY_WHILE_AIMING_AT_COORD` — Native ID `0x48C6231AFB8FE7CD` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGoToEntityWhileAimingAtCoord`
/// - C++ signature: `void TASK_GO_TO_ENTITY_WHILE_AIMING_AT_COORD(Entity p0, Entity p1, Vector3 p2, float p3, float p4, int p5, int p6, Hash p7)`
#[doc(alias = "TASK_GO_TO_ENTITY_WHILE_AIMING_AT_COORD")]
#[doc(alias = "TaskGoToEntityWhileAimingAtCoord")]
#[inline]
pub fn task_go_to_entity_while_aiming_at_coord(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: f32, p5: i32, p6: i32, p7: Hash) {
    invoke(0x48C6231AFB8FE7CD, |args| {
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

/// `TASK::TASK_GRAPPLE` — Native ID `0x310515848865D005` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGrapple`
/// - C++ signature: `int TASK_GRAPPLE(int p0)`
#[doc(alias = "TASK_GRAPPLE")]
#[doc(alias = "TaskGrapple")]
#[inline]
pub fn task_grapple(p0: i32) -> i32 {
    invoke(0x310515848865D005, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::TASK_GUARD_ASSIGNED_DEFENSIVE_AREA` — Native ID `0x420677642D5DF811` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGuardAssignedDefensiveArea`
/// - C++ signature: `void TASK_GUARD_ASSIGNED_DEFENSIVE_AREA(Entity p0, Vector3 p1, float p2, float p3, int p4)`
#[doc(alias = "TASK_GUARD_ASSIGNED_DEFENSIVE_AREA")]
#[doc(alias = "TaskGuardAssignedDefensiveArea")]
#[inline]
pub fn task_guard_assigned_defensive_area(p0: Entity, p1: Vector3, p2: f32, p3: f32, p4: i32) {
    invoke(0x420677642D5DF811, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_GUARD_CURRENT_POSITION` — Native ID `0x8D1C034BB5A75B85` (`corroborated`).
///
/// - FiveM Lua alias: `TaskGuardCurrentPosition`
/// - C++ signature: `void TASK_GUARD_CURRENT_POSITION(Entity p0, float p1, float p2, BOOL p3)`
#[doc(alias = "TASK_GUARD_CURRENT_POSITION")]
#[doc(alias = "TaskGuardCurrentPosition")]
#[inline]
pub fn task_guard_current_position(p0: Entity, p1: f32, p2: f32, p3: bool) {
    invoke(0x8D1C034BB5A75B85, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_HANDS_UP` — Native ID `0x865806EF0D154CE6` (`corroborated`).
///
/// - FiveM Lua alias: `TaskHandsUp`
/// - C++ signature: `void TASK_HANDS_UP(Entity p0, int p1, Entity p2, int p3, int p4)`
#[doc(alias = "TASK_HANDS_UP")]
#[doc(alias = "TaskHandsUp")]
#[inline]
pub fn task_hands_up(p0: Entity, p1: i32, p2: Entity, p3: i32, p4: i32) {
    invoke(0x865806EF0D154CE6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_HELI_CHASE` — Native ID `0xC72F525F537C4E24` (`corroborated`).
///
/// - FiveM Lua alias: `TaskHeliChase`
/// - C++ signature: `void TASK_HELI_CHASE(Entity p0, Entity p1, Vector3 p2)`
#[doc(alias = "TASK_HELI_CHASE")]
#[doc(alias = "TaskHeliChase")]
#[inline]
pub fn task_heli_chase(p0: Entity, p1: Entity, p2: Vector3) {
    invoke(0xC72F525F537C4E24, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_HELI_MISSION` — Native ID `0x785D414B252FD61E` (`corroborated`).
///
/// - FiveM Lua alias: `TaskHeliMission`
/// - C++ signature: `void TASK_HELI_MISSION(Entity p0, Entity p1, Entity p2, Entity p3, Vector3 p4, int p5, float p6, float p7, float p8, int p9, float p10, int p11, Vector3 p12, Vector3 p13)`
#[doc(alias = "TASK_HELI_MISSION")]
#[doc(alias = "TaskHeliMission")]
#[inline]
pub fn task_heli_mission(p0: Entity, p1: Entity, p2: Entity, p3: Entity, p4: Vector3, p5: i32, p6: f32, p7: f32, p8: f32, p9: i32, p10: f32, p11: i32, p12: Vector3, p13: Vector3) {
    invoke(0x785D414B252FD61E, |args| {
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

/// `TASK::TASK_INVESTIGATE` — Native ID `0xF2D80404A37AEBAB` (`corroborated`).
///
/// - FiveM Lua alias: `TaskInvestigate`
/// - C++ signature: `void TASK_INVESTIGATE(Entity p0, Vector3 p1, Any p2, int p3)`
#[doc(alias = "TASK_INVESTIGATE")]
#[doc(alias = "TaskInvestigate")]
#[inline]
pub fn task_investigate(p0: Entity, p1: Vector3, p2: Any, p3: i32) {
    invoke(0xF2D80404A37AEBAB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_JUMP` — Native ID `0xFB1F984EF51BF79E` (`corroborated`).
///
/// - FiveM Lua alias: `TaskJump`
/// - C++ signature: `void TASK_JUMP(Entity p0, BOOL p1)`
#[doc(alias = "TASK_JUMP")]
#[doc(alias = "TaskJump")]
#[inline]
pub fn task_jump(p0: Entity, p1: bool) {
    invoke(0xFB1F984EF51BF79E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_KNOCKED_OUT` — Native ID `0xF5B6A5D706FBD80F` (`corroborated`).
///
/// - FiveM Lua alias: `TaskKnockedOut`
/// - C++ signature: `void TASK_KNOCKED_OUT(Entity p0, int p1, BOOL p2)`
#[doc(alias = "TASK_KNOCKED_OUT")]
#[doc(alias = "TaskKnockedOut")]
#[inline]
pub fn task_knocked_out(p0: Entity, p1: i32, p2: bool) {
    invoke(0xF5B6A5D706FBD80F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_LEAVE_ANY_VEHICLE` — Native ID `0xC090DDB8AFB2AB20` (`corroborated`).
///
/// - FiveM Lua alias: `TaskLeaveAnyVehicle`
/// - C++ signature: `void TASK_LEAVE_ANY_VEHICLE(Entity p0, int p1, int p2)`
#[doc(alias = "TASK_LEAVE_ANY_VEHICLE")]
#[doc(alias = "TaskLeaveAnyVehicle")]
#[inline]
pub fn task_leave_any_vehicle(p0: Entity, p1: i32, p2: i32) {
    invoke(0xC090DDB8AFB2AB20, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_LEAVE_VEHICLE` — Native ID `0x5B6F41FD2C24319E` (`corroborated`).
///
/// - FiveM Lua alias: `TaskLeaveVehicle`
/// - C++ signature: `void TASK_LEAVE_VEHICLE(Entity p0, Entity p1, int p2, Entity p3, Any p4, int p5)`
#[doc(alias = "TASK_LEAVE_VEHICLE")]
#[doc(alias = "TaskLeaveVehicle")]
#[inline]
pub fn task_leave_vehicle(p0: Entity, p1: Entity, p2: i32, p3: Entity, p4: Any, p5: i32) {
    invoke(0x5B6F41FD2C24319E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::TASK_MELEE` — Native ID `0x4C72E4F5B7D3662F` (`corroborated`).
///
/// - FiveM Lua alias: `TaskMelee`
/// - C++ signature: `int TASK_MELEE(Any p0)`
#[doc(alias = "TASK_MELEE")]
#[doc(alias = "TaskMelee")]
#[inline]
pub fn task_melee(p0: Any) -> i32 {
    invoke(0x4C72E4F5B7D3662F, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::TASK_OPEN_VEHICLE_DOOR` — Native ID `0x5B775F9D69A86E56` (`corroborated`).
///
/// - FiveM Lua alias: `TaskOpenVehicleDoor`
/// - C++ signature: `void TASK_OPEN_VEHICLE_DOOR(Entity p0, Entity p1, int p2, int p3, float p4)`
#[doc(alias = "TASK_OPEN_VEHICLE_DOOR")]
#[doc(alias = "TaskOpenVehicleDoor")]
#[inline]
pub fn task_open_vehicle_door(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: f32) {
    invoke(0x5B775F9D69A86E56, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_PARACHUTE` — Native ID `0x68117E542D0E3AC3` (`corroborated`).
///
/// - FiveM Lua alias: `TaskParachute`
/// - C++ signature: `void TASK_PARACHUTE(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "TASK_PARACHUTE")]
#[doc(alias = "TaskParachute")]
#[inline]
pub fn task_parachute(p0: Entity, p1: bool, p2: bool) {
    invoke(0x68117E542D0E3AC3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_PAUSE` — Native ID `0x4F356FBD18C5D992` (`corroborated`).
///
/// - FiveM Lua alias: `TaskPause`
/// - C++ signature: `void TASK_PAUSE(Entity p0, int p1)`
#[doc(alias = "TASK_PAUSE")]
#[doc(alias = "TaskPause")]
#[inline]
pub fn task_pause(p0: Entity, p1: i32) {
    invoke(0x4F356FBD18C5D992, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_PERFORM_SEQUENCE` — Native ID `0x26F275C4A545C679` (`corroborated`).
///
/// - FiveM Lua alias: `TaskPerformSequence`
/// - C++ signature: `void TASK_PERFORM_SEQUENCE(Entity p0, int p1)`
#[doc(alias = "TASK_PERFORM_SEQUENCE")]
#[doc(alias = "TaskPerformSequence")]
#[inline]
pub fn task_perform_sequence(p0: Entity, p1: i32) {
    invoke(0x26F275C4A545C679, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_PERFORM_SEQUENCE_FROM_PROGRESS` — Native ID `0x8CFDCB0F76DDE4E9` (`corroborated`).
///
/// - FiveM Lua alias: `TaskPerformSequenceFromProgress`
/// - C++ signature: `void TASK_PERFORM_SEQUENCE_FROM_PROGRESS(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "TASK_PERFORM_SEQUENCE_FROM_PROGRESS")]
#[doc(alias = "TaskPerformSequenceFromProgress")]
#[inline]
pub fn task_perform_sequence_from_progress(p0: Entity, p1: i32, p2: i32, p3: i32) {
    invoke(0x8CFDCB0F76DDE4E9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_PERSISTENT_CHARACTER` — Native ID `0x42763C27BC6E8FF3` (`corroborated`).
///
/// - FiveM Lua alias: `TaskPersistentCharacter`
/// - C++ signature: `void TASK_PERSISTENT_CHARACTER(Entity p0)`
#[doc(alias = "TASK_PERSISTENT_CHARACTER")]
#[doc(alias = "TaskPersistentCharacter")]
#[inline]
pub fn task_persistent_character(p0: Entity) {
    invoke(0x42763C27BC6E8FF3, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::TASK_PLANE_MISSION` — Native ID `0xAB17C477DC8FC32E` (`corroborated`).
///
/// - FiveM Lua alias: `TaskPlaneMission`
/// - C++ signature: `void TASK_PLANE_MISSION(Entity p0, Entity p1, Entity p2, Entity p3, Vector3 p4, int p5, float p6, float p7, float p8, int p9, Vector3 p10, Vector3 p11)`
#[doc(alias = "TASK_PLANE_MISSION")]
#[doc(alias = "TaskPlaneMission")]
#[inline]
pub fn task_plane_mission(p0: Entity, p1: Entity, p2: Entity, p3: Entity, p4: Vector3, p5: i32, p6: f32, p7: f32, p8: f32, p9: i32, p10: Vector3, p11: Vector3) {
    invoke(0xAB17C477DC8FC32E, |args| {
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

/// `TASK::TASK_PLANE_TAXI` — Native ID `0xBF6EE7295731A94A` (`inferred-medium`).
///
/// - FiveM Lua alias: `TaskPlaneTaxi`
/// - C++ signature: `void TASK_PLANE_TAXI(Entity p0, Entity p1, Vector3 p2, Vector3 p3, float p4)`
#[doc(alias = "TASK_PLANE_TAXI")]
#[doc(alias = "TaskPlaneTaxi")]
#[inline]
pub fn task_plane_taxi(p0: Entity, p1: Entity, p2: Vector3, p3: Vector3, p4: f32) {
    invoke(0xBF6EE7295731A94A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_PLANT_BOMB` — Native ID `0x77F8B2C300962D33` (`inferred-medium`).
///
/// - FiveM Lua alias: `TaskPlantBomb`
/// - C++ signature: `void TASK_PLANT_BOMB(Entity p0, Vector3 p1, int p2)`
#[doc(alias = "TASK_PLANT_BOMB")]
#[doc(alias = "TaskPlantBomb")]
#[inline]
pub fn task_plant_bomb(p0: Entity, p1: Vector3, p2: i32) {
    invoke(0x77F8B2C300962D33, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_POLICE` — Native ID `0xA3F46D34A1C2DB17` (`inferred-medium`).
///
/// - FiveM Lua alias: `TaskPolice`
/// - C++ signature: `BOOL TASK_POLICE(Entity p0, BOOL p1)`
#[doc(alias = "TASK_POLICE")]
#[doc(alias = "TaskPolice")]
#[inline]
pub fn task_police(p0: Entity, p1: bool) -> bool {
    invoke(0xA3F46D34A1C2DB17, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_PUT_PED_DIRECTLY_INTO_COVER` — Native ID `0x941E0131BE8DC6C1` (`corroborated`).
///
/// - FiveM Lua alias: `TaskPutPedDirectlyIntoCover`
/// - C++ signature: `void TASK_PUT_PED_DIRECTLY_INTO_COVER(Entity p0, Vector3 p1, int p2, BOOL p3, float p4, BOOL p5, BOOL p6, int p7, BOOL p8, BOOL p9, BOOL p10)`
#[doc(alias = "TASK_PUT_PED_DIRECTLY_INTO_COVER")]
#[doc(alias = "TaskPutPedDirectlyIntoCover")]
#[inline]
pub fn task_put_ped_directly_into_cover(p0: Entity, p1: Vector3, p2: i32, p3: bool, p4: f32, p5: bool, p6: bool, p7: i32, p8: bool, p9: bool, p10: bool) {
    invoke(0x941E0131BE8DC6C1, |args| {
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

/// `TASK::TASK_PUT_PED_DIRECTLY_INTO_GRAPPLE` — Native ID `0x776285A45FA0C0DF` (`corroborated`).
///
/// - FiveM Lua alias: `TaskPutPedDirectlyIntoGrapple`
/// - C++ signature: `void TASK_PUT_PED_DIRECTLY_INTO_GRAPPLE(int p0)`
#[doc(alias = "TASK_PUT_PED_DIRECTLY_INTO_GRAPPLE")]
#[doc(alias = "TaskPutPedDirectlyIntoGrapple")]
#[inline]
pub fn task_put_ped_directly_into_grapple(p0: i32) {
    invoke(0x776285A45FA0C0DF, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::TASK_PUT_PED_DIRECTLY_INTO_MELEE` — Native ID `0x789001C6E3932EB5` (`corroborated`).
///
/// - FiveM Lua alias: `TaskPutPedDirectlyIntoMelee`
/// - C++ signature: `void TASK_PUT_PED_DIRECTLY_INTO_MELEE(int p0)`
#[doc(alias = "TASK_PUT_PED_DIRECTLY_INTO_MELEE")]
#[doc(alias = "TaskPutPedDirectlyIntoMelee")]
#[inline]
pub fn task_put_ped_directly_into_melee(p0: i32) {
    invoke(0x789001C6E3932EB5, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::TASK_RAPPEL_FROM_HELI` — Native ID `0xED06E9B6F696C4FC` (`corroborated`).
///
/// - FiveM Lua alias: `TaskRappelFromHeli`
/// - C++ signature: `void TASK_RAPPEL_FROM_HELI(Entity p0, float p1)`
#[doc(alias = "TASK_RAPPEL_FROM_HELI")]
#[doc(alias = "TaskRappelFromHeli")]
#[inline]
pub fn task_rappel_from_heli(p0: Entity, p1: f32) {
    invoke(0xED06E9B6F696C4FC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_REACT` — Native ID `0x6DF1E48F3B3CD3CE` (`corroborated`).
///
/// - FiveM Lua alias: `TaskReact`
/// - C++ signature: `void TASK_REACT(Entity p0, Entity p1, Vector3 p2, Hash p3, float p4, float p5, int p6)`
#[doc(alias = "TASK_REACT")]
#[doc(alias = "TaskReact")]
#[inline]
pub fn task_react(p0: Entity, p1: Entity, p2: Vector3, p3: Hash, p4: f32, p5: f32, p6: i32) {
    invoke(0x6DF1E48F3B3CD3CE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_RELOAD_WEAPON` — Native ID `0xA94632D29D2D6E90` (`corroborated`).
///
/// - FiveM Lua alias: `TaskReloadWeapon`
/// - C++ signature: `void TASK_RELOAD_WEAPON(Entity p0, BOOL p1)`
#[doc(alias = "TASK_RELOAD_WEAPON")]
#[doc(alias = "TaskReloadWeapon")]
#[inline]
pub fn task_reload_weapon(p0: Entity, p1: bool) {
    invoke(0xA94632D29D2D6E90, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_SEEK_CLEAR_LOS_TO_ENTITY` — Native ID `0x9773DF5B7280D59C` (`corroborated`).
///
/// - FiveM Lua alias: `TaskSeekClearLosToEntity`
/// - C++ signature: `void TASK_SEEK_CLEAR_LOS_TO_ENTITY(Entity p0, Entity p1, float p2, float p3, float p4)`
#[doc(alias = "TASK_SEEK_CLEAR_LOS_TO_ENTITY")]
#[doc(alias = "TaskSeekClearLosToEntity")]
#[inline]
pub fn task_seek_clear_los_to_entity(p0: Entity, p1: Entity, p2: f32, p3: f32, p4: f32) {
    invoke(0x9773DF5B7280D59C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_SET_BLOCKING_OF_NON_TEMPORARY_EVENTS` — Native ID `0x677CE2966F2DEA9E` (`corroborated`).
///
/// - FiveM Lua alias: `TaskSetBlockingOfNonTemporaryEvents`
/// - C++ signature: `void TASK_SET_BLOCKING_OF_NON_TEMPORARY_EVENTS(Entity p0, BOOL p1)`
#[doc(alias = "TASK_SET_BLOCKING_OF_NON_TEMPORARY_EVENTS")]
#[doc(alias = "TaskSetBlockingOfNonTemporaryEvents")]
#[inline]
pub fn task_set_blocking_of_non_temporary_events(p0: Entity, p1: bool) {
    invoke(0x677CE2966F2DEA9E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_SET_SPHERE_DEFENSIVE_AREA` — Native ID `0x74AD565B6CC3F9AE` (`corroborated`).
///
/// - FiveM Lua alias: `TaskSetSphereDefensiveArea`
/// - C++ signature: `void TASK_SET_SPHERE_DEFENSIVE_AREA(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "TASK_SET_SPHERE_DEFENSIVE_AREA")]
#[doc(alias = "TaskSetSphereDefensiveArea")]
#[inline]
pub fn task_set_sphere_defensive_area(p0: Entity, p1: Vector3, p2: f32) {
    invoke(0x74AD565B6CC3F9AE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_SHOCKING_EVENT_REACT` — Native ID `0x27C7F9A4BADBE634` (`corroborated`).
///
/// - FiveM Lua alias: `TaskShockingEventReact`
/// - C++ signature: `void TASK_SHOCKING_EVENT_REACT(Entity p0, int p1, BOOL p2)`
#[doc(alias = "TASK_SHOCKING_EVENT_REACT")]
#[doc(alias = "TaskShockingEventReact")]
#[inline]
pub fn task_shocking_event_react(p0: Entity, p1: i32, p2: bool) {
    invoke(0x27C7F9A4BADBE634, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_SHOOT_WITH_WEAPON` — Native ID `0xD675188DF7556A17` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `TaskShootWithWeapon`
/// - C++ signature: `void TASK_SHOOT_WITH_WEAPON(Entity p0, Any p1)`
#[doc(alias = "TASK_SHOOT_WITH_WEAPON")]
#[doc(alias = "TaskShootWithWeapon")]
#[inline]
pub fn task_shoot_with_weapon(p0: Entity, p1: Any) {
    invoke(0xD675188DF7556A17, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_SHUFFLE_TO_NEXT_VEHICLE_SEAT` — Native ID `0x4259BC148557FDF6` (`corroborated`).
///
/// - FiveM Lua alias: `TaskShuffleToNextVehicleSeat`
/// - C++ signature: `void TASK_SHUFFLE_TO_NEXT_VEHICLE_SEAT(Entity p0, Entity p1, int p2)`
#[doc(alias = "TASK_SHUFFLE_TO_NEXT_VEHICLE_SEAT")]
#[doc(alias = "TaskShuffleToNextVehicleSeat")]
#[inline]
pub fn task_shuffle_to_next_vehicle_seat(p0: Entity, p1: Entity, p2: i32) {
    invoke(0x4259BC148557FDF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_SKY_DIVE` — Native ID `0x1AC94F5F9FE8C930` (`corroborated`).
///
/// - FiveM Lua alias: `TaskSkyDive`
/// - C++ signature: `void TASK_SKY_DIVE(Entity p0, BOOL p1)`
#[doc(alias = "TASK_SKY_DIVE")]
#[doc(alias = "TaskSkyDive")]
#[inline]
pub fn task_sky_dive(p0: Entity, p1: bool) {
    invoke(0x1AC94F5F9FE8C930, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_STAND_STILL` — Native ID `0x126CE6A66E641EC1` (`corroborated`).
///
/// - FiveM Lua alias: `TaskStandStill`
/// - C++ signature: `void TASK_STAND_STILL(Entity p0, int p1)`
#[doc(alias = "TASK_STAND_STILL")]
#[doc(alias = "TaskStandStill")]
#[inline]
pub fn task_stand_still(p0: Entity, p1: i32) {
    invoke(0x126CE6A66E641EC1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_START_SCENARIO_AT_POSITION` — Native ID `0xCB50C32EB2E09E03` (`corroborated`).
///
/// - FiveM Lua alias: `TaskStartScenarioAtPosition`
/// - C++ signature: `void TASK_START_SCENARIO_AT_POSITION(Entity p0, Hash p1, Vector3 p2, float p3, int p4, BOOL p5, BOOL p6, int p7, float p8, BOOL p9)`
#[doc(alias = "TASK_START_SCENARIO_AT_POSITION")]
#[doc(alias = "TaskStartScenarioAtPosition")]
#[inline]
pub fn task_start_scenario_at_position(p0: Entity, p1: Hash, p2: Vector3, p3: f32, p4: i32, p5: bool, p6: bool, p7: i32, p8: f32, p9: bool) {
    invoke(0xCB50C32EB2E09E03, |args| {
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

/// `TASK::TASK_START_SCENARIO_IN_PLACE_HASH` — Native ID `0xEDD6EAB0ADB4ABC9` (`corroborated`).
///
/// - FiveM Lua alias: `TaskStartScenarioInPlaceHash`
/// - C++ signature: `void TASK_START_SCENARIO_IN_PLACE_HASH(Entity p0, Hash p1, int p2, BOOL p3, Hash p4, float p5, BOOL p6)`
#[doc(alias = "TASK_START_SCENARIO_IN_PLACE_HASH")]
#[doc(alias = "TaskStartScenarioInPlaceHash")]
#[inline]
pub fn task_start_scenario_in_place_hash(p0: Entity, p1: Hash, p2: i32, p3: bool, p4: Hash, p5: f32, p6: bool) {
    invoke(0xEDD6EAB0ADB4ABC9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_SWAP_FISHING_BAIT` — Native ID `0x58D8DD25D3D753CF` (`corroborated`).
///
/// - FiveM Lua alias: `TaskSwapFishingBait`
/// - C++ signature: `void TASK_SWAP_FISHING_BAIT(Entity p0, int p1, Any p2)`
#[doc(alias = "TASK_SWAP_FISHING_BAIT")]
#[doc(alias = "TaskSwapFishingBait")]
#[inline]
pub fn task_swap_fishing_bait(p0: Entity, p1: i32, p2: Any) {
    invoke(0x58D8DD25D3D753CF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_TURN_PED_TO_FACE_COORD` — Native ID `0xF53C7A8EE2256CF5` (`corroborated`).
///
/// - FiveM Lua alias: `TaskTurnPedToFaceCoord`
/// - C++ signature: `void TASK_TURN_PED_TO_FACE_COORD(Entity p0, Vector3 p1, int p2)`
#[doc(alias = "TASK_TURN_PED_TO_FACE_COORD")]
#[doc(alias = "TaskTurnPedToFaceCoord")]
#[inline]
pub fn task_turn_ped_to_face_coord(p0: Entity, p1: Vector3, p2: i32) {
    invoke(0xF53C7A8EE2256CF5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_TURN_PED_TO_FACE_ENTITY` — Native ID `0xEEACAC53A52DC2BF` (`corroborated`).
///
/// - FiveM Lua alias: `TaskTurnPedToFaceEntity`
/// - C++ signature: `void TASK_TURN_PED_TO_FACE_ENTITY(Entity p0, Entity p1, int p2, float p3, float p4, float p5)`
#[doc(alias = "TASK_TURN_PED_TO_FACE_ENTITY")]
#[doc(alias = "TaskTurnPedToFaceEntity")]
#[inline]
pub fn task_turn_ped_to_face_entity(p0: Entity, p1: Entity, p2: i32, p3: f32, p4: f32, p5: f32) {
    invoke(0xEEACAC53A52DC2BF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::TASK_TURN_TO_FACE_CLOSEST_PED` — Native ID `0x2422C90D7BE86BE6` (`corroborated`).
///
/// - FiveM Lua alias: `TaskTurnToFaceClosestPed`
/// - C++ signature: `void TASK_TURN_TO_FACE_CLOSEST_PED(Entity p0, float p1, float p2, int p3)`
#[doc(alias = "TASK_TURN_TO_FACE_CLOSEST_PED")]
#[doc(alias = "TaskTurnToFaceClosestPed")]
#[inline]
pub fn task_turn_to_face_closest_ped(p0: Entity, p1: f32, p2: f32, p3: i32) {
    invoke(0x2422C90D7BE86BE6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_USE_NEAREST_SCENARIO_CHAIN_TO_COORD` — Native ID `0x818FD74C6025E4C2` (`corroborated`).
///
/// - FiveM Lua alias: `TaskUseNearestScenarioChainToCoord`
/// - C++ signature: `void TASK_USE_NEAREST_SCENARIO_CHAIN_TO_COORD(Entity p0, Entity p1, float p2, int p3, BOOL p4, BOOL p5, BOOL p6)`
#[doc(alias = "TASK_USE_NEAREST_SCENARIO_CHAIN_TO_COORD")]
#[doc(alias = "TaskUseNearestScenarioChainToCoord")]
#[inline]
pub fn task_use_nearest_scenario_chain_to_coord(p0: Entity, p1: Entity, p2: f32, p3: i32, p4: bool, p5: bool, p6: bool) {
    invoke(0x818FD74C6025E4C2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_USE_NEAREST_SCENARIO_TO_COORD` — Native ID `0x9991D4F1CDD40215` (`corroborated`).
///
/// - FiveM Lua alias: `TaskUseNearestScenarioToCoord`
/// - C++ signature: `void TASK_USE_NEAREST_SCENARIO_TO_COORD(Entity p0, Vector3 p1, float p2, int p3, BOOL p4, BOOL p5, BOOL p6, BOOL p7)`
#[doc(alias = "TASK_USE_NEAREST_SCENARIO_TO_COORD")]
#[doc(alias = "TaskUseNearestScenarioToCoord")]
#[inline]
pub fn task_use_nearest_scenario_to_coord(p0: Entity, p1: Vector3, p2: f32, p3: i32, p4: bool, p5: bool, p6: bool, p7: bool) {
    invoke(0x9991D4F1CDD40215, |args| {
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

/// `TASK::TASK_USE_NEAREST_SCENARIO_TO_COORD_WARP` — Native ID `0xC094893CA71D1F0D` (`corroborated`).
///
/// - FiveM Lua alias: `TaskUseNearestScenarioToCoordWarp`
/// - C++ signature: `void TASK_USE_NEAREST_SCENARIO_TO_COORD_WARP(Entity p0, Vector3 p1, float p2, int p3, BOOL p4, BOOL p5, BOOL p6, BOOL p7)`
#[doc(alias = "TASK_USE_NEAREST_SCENARIO_TO_COORD_WARP")]
#[doc(alias = "TaskUseNearestScenarioToCoordWarp")]
#[inline]
pub fn task_use_nearest_scenario_to_coord_warp(p0: Entity, p1: Vector3, p2: f32, p3: i32, p4: bool, p5: bool, p6: bool, p7: bool) {
    invoke(0xC094893CA71D1F0D, |args| {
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

/// `TASK::TASK_USE_SCENARIO_POINT` — Native ID `0xB4957DE3332519CD` (`corroborated`).
///
/// - FiveM Lua alias: `TaskUseScenarioPoint`
/// - C++ signature: `void TASK_USE_SCENARIO_POINT(Entity p0, Entity p1, int p2, int p3, BOOL p4, BOOL p5, Hash p6, BOOL p7, float p8, BOOL p9, BOOL p10)`
#[doc(alias = "TASK_USE_SCENARIO_POINT")]
#[doc(alias = "TaskUseScenarioPoint")]
#[inline]
pub fn task_use_scenario_point(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: bool, p5: bool, p6: Hash, p7: bool, p8: f32, p9: bool, p10: bool) {
    invoke(0xB4957DE3332519CD, |args| {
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

/// `TASK::TASK_VEHICLE_AIM_AT_COORD` — Native ID `0x07BB43F0BB83E161` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleAimAtCoord`
/// - C++ signature: `void TASK_VEHICLE_AIM_AT_COORD(Entity p0, Vector3 p1)`
#[doc(alias = "TASK_VEHICLE_AIM_AT_COORD")]
#[doc(alias = "TaskVehicleAimAtCoord")]
#[inline]
pub fn task_vehicle_aim_at_coord(p0: Entity, p1: Vector3) {
    invoke(0x07BB43F0BB83E161, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_VEHICLE_AIM_AT_PED` — Native ID `0xD4F74F681BE77AA6` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleAimAtPed`
/// - C++ signature: `void TASK_VEHICLE_AIM_AT_PED(Entity p0, Entity p1)`
#[doc(alias = "TASK_VEHICLE_AIM_AT_PED")]
#[doc(alias = "TaskVehicleAimAtPed")]
#[inline]
pub fn task_vehicle_aim_at_ped(p0: Entity, p1: Entity) {
    invoke(0xD4F74F681BE77AA6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_VEHICLE_CHASE` — Native ID `0xFC9C4CACC3F7571C` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleChase`
/// - C++ signature: `void TASK_VEHICLE_CHASE(Entity p0, Entity p1, int p2)`
#[doc(alias = "TASK_VEHICLE_CHASE")]
#[doc(alias = "TaskVehicleChase")]
#[inline]
pub fn task_vehicle_chase(p0: Entity, p1: Entity, p2: i32) {
    invoke(0xFC9C4CACC3F7571C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_VEHICLE_DRIVE_STRAIGHT_TO_POINT` — Native ID `0x69A0F5D6F7600D04` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `TaskVehicleDriveStraightToPoint`
/// - C++ signature: `void TASK_VEHICLE_DRIVE_STRAIGHT_TO_POINT(Entity p0, Entity p1, Vector3 p2, float p3, float p4, Hash p5, BOOL p6)`
#[doc(alias = "TASK_VEHICLE_DRIVE_STRAIGHT_TO_POINT")]
#[doc(alias = "TaskVehicleDriveStraightToPoint")]
#[inline]
pub fn task_vehicle_drive_straight_to_point(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: f32, p5: Hash, p6: bool) {
    invoke(0x69A0F5D6F7600D04, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_VEHICLE_DRIVE_TO_COORD` — Native ID `0x9A6288581D5D55D0` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleDriveToCoord`
/// - C++ signature: `void TASK_VEHICLE_DRIVE_TO_COORD(Entity p0, Entity p1, Vector3 p2, float p3, int p4, Hash p5, int p6, float p7, float p8)`
#[doc(alias = "TASK_VEHICLE_DRIVE_TO_COORD")]
#[doc(alias = "TaskVehicleDriveToCoord")]
#[inline]
pub fn task_vehicle_drive_to_coord(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: i32, p5: Hash, p6: i32, p7: f32, p8: f32) {
    invoke(0x9A6288581D5D55D0, |args| {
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

/// `TASK::TASK_VEHICLE_DRIVE_TO_DESTINATION` — Native ID `0xEBCABA7C80DBE5F2` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleDriveToDestination`
/// - C++ signature: `void TASK_VEHICLE_DRIVE_TO_DESTINATION(Entity p0, Entity p1, Vector3 p2, float p3, Hash p4, int p5, float p6, float p7, BOOL p8, BOOL p9)`
#[doc(alias = "TASK_VEHICLE_DRIVE_TO_DESTINATION")]
#[doc(alias = "TaskVehicleDriveToDestination")]
#[inline]
pub fn task_vehicle_drive_to_destination(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: Hash, p5: i32, p6: f32, p7: f32, p8: bool, p9: bool) {
    invoke(0xEBCABA7C80DBE5F2, |args| {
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

/// `TASK::TASK_VEHICLE_DRIVE_WANDER` — Native ID `0x62CC82FFB7FEBD6A` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleDriveWander`
/// - C++ signature: `void TASK_VEHICLE_DRIVE_WANDER(Entity p0, Entity p1, float p2, Hash p3, BOOL p4)`
#[doc(alias = "TASK_VEHICLE_DRIVE_WANDER")]
#[doc(alias = "TaskVehicleDriveWander")]
#[inline]
pub fn task_vehicle_drive_wander(p0: Entity, p1: Entity, p2: f32, p3: Hash, p4: bool) {
    invoke(0x62CC82FFB7FEBD6A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_VEHICLE_ESCORT` — Native ID `0xA0CFDBFFF0591B48` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleEscort`
/// - C++ signature: `void TASK_VEHICLE_ESCORT(Entity p0, Entity p1, Entity p2, int p3, float p4, Hash p5, float p6)`
#[doc(alias = "TASK_VEHICLE_ESCORT")]
#[doc(alias = "TaskVehicleEscort")]
#[inline]
pub fn task_vehicle_escort(p0: Entity, p1: Entity, p2: Entity, p3: i32, p4: f32, p5: Hash, p6: f32) {
    invoke(0xA0CFDBFFF0591B48, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_VEHICLE_FOLLOW` — Native ID `0xF9D91C4903ABA560` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleFollow`
/// - C++ signature: `void TASK_VEHICLE_FOLLOW(Entity p0, Entity p1, Entity p2, float p3, Hash p4, int p5, BOOL p6)`
#[doc(alias = "TASK_VEHICLE_FOLLOW")]
#[doc(alias = "TaskVehicleFollow")]
#[inline]
pub fn task_vehicle_follow(p0: Entity, p1: Entity, p2: Entity, p3: f32, p4: Hash, p5: i32, p6: bool) {
    invoke(0xF9D91C4903ABA560, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_VEHICLE_GOTO_NAVMESH` — Native ID `0xC3101D11E6A5114E` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleGotoNavmesh`
/// - C++ signature: `void TASK_VEHICLE_GOTO_NAVMESH(Entity p0, Entity p1, Vector3 p2, float p3, Hash p4, float p5)`
#[doc(alias = "TASK_VEHICLE_GOTO_NAVMESH")]
#[doc(alias = "TaskVehicleGotoNavmesh")]
#[inline]
pub fn task_vehicle_goto_navmesh(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: Hash, p5: f32) {
    invoke(0xC3101D11E6A5114E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::TASK_VEHICLE_MISSION` — Native ID `0x10C943219A6BD81F` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleMission`
/// - C++ signature: `void TASK_VEHICLE_MISSION(Entity p0, Entity p1, Entity p2, int p3, float p4, Hash p5, float p6, float p7, BOOL p8)`
#[doc(alias = "TASK_VEHICLE_MISSION")]
#[doc(alias = "TaskVehicleMission")]
#[inline]
pub fn task_vehicle_mission(p0: Entity, p1: Entity, p2: Entity, p3: i32, p4: f32, p5: Hash, p6: f32, p7: f32, p8: bool) {
    invoke(0x10C943219A6BD81F, |args| {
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

/// `TASK::TASK_VEHICLE_MISSION_COORS_TARGET` — Native ID `0x88CE073C0F50DF55` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleMissionCoorsTarget`
/// - C++ signature: `void TASK_VEHICLE_MISSION_COORS_TARGET(Entity p0, Entity p1, Vector3 p2, int p3, float p4, Hash p5, float p6, float p7, BOOL p8)`
#[doc(alias = "TASK_VEHICLE_MISSION_COORS_TARGET")]
#[doc(alias = "TaskVehicleMissionCoorsTarget")]
#[inline]
pub fn task_vehicle_mission_coors_target(p0: Entity, p1: Entity, p2: Vector3, p3: i32, p4: f32, p5: Hash, p6: f32, p7: f32, p8: bool) {
    invoke(0x88CE073C0F50DF55, |args| {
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

/// `TASK::TASK_VEHICLE_MISSION_PED_TARGET` — Native ID `0x0EA29A856BABAD72` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleMissionPedTarget`
/// - C++ signature: `void TASK_VEHICLE_MISSION_PED_TARGET(Entity p0, Entity p1, Entity p2, int p3, float p4, Hash p5, float p6, float p7, BOOL p8)`
#[doc(alias = "TASK_VEHICLE_MISSION_PED_TARGET")]
#[doc(alias = "TaskVehicleMissionPedTarget")]
#[inline]
pub fn task_vehicle_mission_ped_target(p0: Entity, p1: Entity, p2: Entity, p3: i32, p4: f32, p5: Hash, p6: f32, p7: f32, p8: bool) {
    invoke(0x0EA29A856BABAD72, |args| {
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

/// `TASK::TASK_VEHICLE_PARK` — Native ID `0x9715C8B1F0C1CB16` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehiclePark`
/// - C++ signature: `void TASK_VEHICLE_PARK(Entity p0, Entity p1, Vector3 p2, float p3, int p4, float p5, BOOL p6)`
#[doc(alias = "TASK_VEHICLE_PARK")]
#[doc(alias = "TaskVehiclePark")]
#[inline]
pub fn task_vehicle_park(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: i32, p5: f32, p6: bool) {
    invoke(0x9715C8B1F0C1CB16, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::TASK_VEHICLE_SHOOT_AT_COORD` — Native ID `0x2C636492AE6F8691` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleShootAtCoord`
/// - C++ signature: `void TASK_VEHICLE_SHOOT_AT_COORD(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "TASK_VEHICLE_SHOOT_AT_COORD")]
#[doc(alias = "TaskVehicleShootAtCoord")]
#[inline]
pub fn task_vehicle_shoot_at_coord(p0: Entity, p1: Vector3, p2: f32) {
    invoke(0x2C636492AE6F8691, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_VEHICLE_SHOOT_AT_PED` — Native ID `0x778DEB27EF54EF84` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleShootAtPed`
/// - C++ signature: `void TASK_VEHICLE_SHOOT_AT_PED(Entity p0, Entity p1, float p2)`
#[doc(alias = "TASK_VEHICLE_SHOOT_AT_PED")]
#[doc(alias = "TaskVehicleShootAtPed")]
#[inline]
pub fn task_vehicle_shoot_at_ped(p0: Entity, p1: Entity, p2: f32) {
    invoke(0x778DEB27EF54EF84, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_VEHICLE_TEMP_ACTION` — Native ID `0x4CC61ED63BD62311` (`corroborated`).
///
/// - FiveM Lua alias: `TaskVehicleTempAction`
/// - C++ signature: `void TASK_VEHICLE_TEMP_ACTION(Entity p0, Entity p1, int p2, int p3)`
#[doc(alias = "TASK_VEHICLE_TEMP_ACTION")]
#[doc(alias = "TaskVehicleTempAction")]
#[inline]
pub fn task_vehicle_temp_action(p0: Entity, p1: Entity, p2: i32, p3: i32) {
    invoke(0x4CC61ED63BD62311, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_WALK_AWAY` — Native ID `0xE197A706FB530538` (`corroborated`).
///
/// - FiveM Lua alias: `TaskWalkAway`
/// - C++ signature: `void TASK_WALK_AWAY(Entity p0, Entity p1)`
#[doc(alias = "TASK_WALK_AWAY")]
#[doc(alias = "TaskWalkAway")]
#[inline]
pub fn task_walk_away(p0: Entity, p1: Entity) {
    invoke(0xE197A706FB530538, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_WANDER_AND_CONVERSE_WITH_PED` — Native ID `0xF78CE8CD753892EB` (`corroborated`).
///
/// - FiveM Lua alias: `TaskWanderAndConverseWithPed`
/// - C++ signature: `void TASK_WANDER_AND_CONVERSE_WITH_PED(Entity p0, Entity p1, BOOL p2, BOOL p3)`
#[doc(alias = "TASK_WANDER_AND_CONVERSE_WITH_PED")]
#[doc(alias = "TaskWanderAndConverseWithPed")]
#[inline]
pub fn task_wander_and_converse_with_ped(p0: Entity, p1: Entity, p2: bool, p3: bool) {
    invoke(0xF78CE8CD753892EB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::TASK_WANDER_IN_AREA` — Native ID `0x5C5F0CEA1FABCB93` (`corroborated`).
///
/// - FiveM Lua alias: `TaskWanderInArea`
/// - C++ signature: `void TASK_WANDER_IN_AREA(Entity p0, Vector3 p1, float p2, float p3, float p4, BOOL p5)`
#[doc(alias = "TASK_WANDER_IN_AREA")]
#[doc(alias = "TaskWanderInArea")]
#[inline]
pub fn task_wander_in_area(p0: Entity, p1: Vector3, p2: f32, p3: f32, p4: f32, p5: bool) {
    invoke(0x5C5F0CEA1FABCB93, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::TASK_WANDER_IN_VOLUME` — Native ID `0x884D7BDB6025E978` (`corroborated`).
///
/// - FiveM Lua alias: `TaskWanderInVolume`
/// - C++ signature: `void TASK_WANDER_IN_VOLUME(Entity p0, int p1, float p2, float p3, BOOL p4)`
#[doc(alias = "TASK_WANDER_IN_VOLUME")]
#[doc(alias = "TaskWanderInVolume")]
#[inline]
pub fn task_wander_in_volume(p0: Entity, p1: i32, p2: f32, p3: f32, p4: bool) {
    invoke(0x884D7BDB6025E978, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::TASK_WANDER_STANDARD` — Native ID `0xD8B095E444631F88` (`corroborated`).
///
/// - FiveM Lua alias: `TaskWanderStandard`
/// - C++ signature: `void TASK_WANDER_STANDARD(Entity p0, float p1, int p2)`
#[doc(alias = "TASK_WANDER_STANDARD")]
#[doc(alias = "TaskWanderStandard")]
#[inline]
pub fn task_wander_standard(p0: Entity, p1: f32, p2: i32) {
    invoke(0xD8B095E444631F88, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::TASK_WANDER_SWIM` — Native ID `0x74380FC4AD815C24` (`corroborated`).
///
/// - FiveM Lua alias: `TaskWanderSwim`
/// - C++ signature: `void TASK_WANDER_SWIM(Entity p0, float p1)`
#[doc(alias = "TASK_WANDER_SWIM")]
#[doc(alias = "TaskWanderSwim")]
#[inline]
pub fn task_wander_swim(p0: Entity, p1: f32) {
    invoke(0x74380FC4AD815C24, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::TASK_WARP_PED_INTO_VEHICLE` — Native ID `0xEE3A097B6582F6EB` (`corroborated`).
///
/// - FiveM Lua alias: `TaskWarpPedIntoVehicle`
/// - C++ signature: `void TASK_WARP_PED_INTO_VEHICLE(Entity p0, Entity p1, int p2)`
#[doc(alias = "TASK_WARP_PED_INTO_VEHICLE")]
#[doc(alias = "TaskWarpPedIntoVehicle")]
#[inline]
pub fn task_warp_ped_into_vehicle(p0: Entity, p1: Entity, p2: i32) {
    invoke(0xEE3A097B6582F6EB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::UNCUFF_PED` — Native ID `0x707803B098BF90D3` (`corroborated`).
///
/// - FiveM Lua alias: `UncuffPed`
/// - C++ signature: `void UNCUFF_PED(Entity p0)`
#[doc(alias = "UNCUFF_PED")]
#[doc(alias = "UncuffPed")]
#[inline]
pub fn uncuff_ped(p0: Entity) {
    invoke(0x707803B098BF90D3, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::UPDATE_TASK_HANDS_UP_DURATION` — Native ID `0x876C37CB56703502` (`corroborated`).
///
/// - FiveM Lua alias: `UpdateTaskHandsUpDuration`
/// - C++ signature: `void UPDATE_TASK_HANDS_UP_DURATION(Entity p0, int p1)`
#[doc(alias = "UPDATE_TASK_HANDS_UP_DURATION")]
#[doc(alias = "UpdateTaskHandsUpDuration")]
#[inline]
pub fn update_task_hands_up_duration(p0: Entity, p1: i32) {
    invoke(0x876C37CB56703502, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::UPDATE_TASK_SWEEP_AIM_POSITION` — Native ID `0x2018D503E01EC7B9` (`inferred-medium`).
///
/// - FiveM Lua alias: `UpdateTaskSweepAimPosition`
/// - C++ signature: `void UPDATE_TASK_SWEEP_AIM_POSITION(Entity p0, Vector3 p1)`
#[doc(alias = "UPDATE_TASK_SWEEP_AIM_POSITION")]
#[doc(alias = "UpdateTaskSweepAimPosition")]
#[inline]
pub fn update_task_sweep_aim_position(p0: Entity, p1: Vector3) {
    invoke(0x2018D503E01EC7B9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::USE_WAYPOINT_RECORDING_AS_ASSISTED_MOVEMENT_ROUTE` — Native ID `0x94EF6A4AA5CAC471` (`corroborated`).
///
/// - FiveM Lua alias: `UseWaypointRecordingAsAssistedMovementRoute`
/// - C++ signature: `void USE_WAYPOINT_RECORDING_AS_ASSISTED_MOVEMENT_ROUTE(int p0, BOOL p1, float p2, float p3, BOOL p4, BOOL p5, BOOL p6)`
#[doc(alias = "USE_WAYPOINT_RECORDING_AS_ASSISTED_MOVEMENT_ROUTE")]
#[doc(alias = "UseWaypointRecordingAsAssistedMovementRoute")]
#[inline]
pub fn use_waypoint_recording_as_assisted_movement_route(p0: i32, p1: bool, p2: f32, p3: f32, p4: bool, p5: bool, p6: bool) {
    invoke(0x94EF6A4AA5CAC471, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::VEHICLE_WAYPOINT_PLAYBACK_GET_IS_PAUSED` — Native ID `0xE74F4F76B292CF54` (`corroborated`).
///
/// - FiveM Lua alias: `VehicleWaypointPlaybackGetIsPaused`
/// - C++ signature: `BOOL VEHICLE_WAYPOINT_PLAYBACK_GET_IS_PAUSED(Entity p0)`
#[doc(alias = "VEHICLE_WAYPOINT_PLAYBACK_GET_IS_PAUSED")]
#[doc(alias = "VehicleWaypointPlaybackGetIsPaused")]
#[inline]
pub fn vehicle_waypoint_playback_get_is_paused(p0: Entity) -> bool {
    invoke(0xE74F4F76B292CF54, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::VEHICLE_WAYPOINT_PLAYBACK_OVERRIDE_SPEED` — Native ID `0x1F5BCE28EDE0FA6C` (`corroborated`).
///
/// - FiveM Lua alias: `VehicleWaypointPlaybackOverrideSpeed`
/// - C++ signature: `void VEHICLE_WAYPOINT_PLAYBACK_OVERRIDE_SPEED(Entity p0, float p1)`
#[doc(alias = "VEHICLE_WAYPOINT_PLAYBACK_OVERRIDE_SPEED")]
#[doc(alias = "VehicleWaypointPlaybackOverrideSpeed")]
#[inline]
pub fn vehicle_waypoint_playback_override_speed(p0: Entity, p1: f32) {
    invoke(0x1F5BCE28EDE0FA6C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::VEHICLE_WAYPOINT_PLAYBACK_PAUSE` — Native ID `0x8C99943A75B1953C` (`corroborated`).
///
/// - FiveM Lua alias: `VehicleWaypointPlaybackPause`
/// - C++ signature: `void VEHICLE_WAYPOINT_PLAYBACK_PAUSE(Entity p0)`
#[doc(alias = "VEHICLE_WAYPOINT_PLAYBACK_PAUSE")]
#[doc(alias = "VehicleWaypointPlaybackPause")]
#[inline]
pub fn vehicle_waypoint_playback_pause(p0: Entity) {
    invoke(0x8C99943A75B1953C, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::VEHICLE_WAYPOINT_PLAYBACK_RESUME` — Native ID `0x87C62B6D23FB0355` (`corroborated`).
///
/// - FiveM Lua alias: `VehicleWaypointPlaybackResume`
/// - C++ signature: `void VEHICLE_WAYPOINT_PLAYBACK_RESUME(Entity p0)`
#[doc(alias = "VEHICLE_WAYPOINT_PLAYBACK_RESUME")]
#[doc(alias = "VehicleWaypointPlaybackResume")]
#[inline]
pub fn vehicle_waypoint_playback_resume(p0: Entity) {
    invoke(0x87C62B6D23FB0355, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::VEHICLE_WAYPOINT_PLAYBACK_USE_DEFAULT_SPEED` — Native ID `0x2D7B769CA314DA58` (`corroborated`).
///
/// - FiveM Lua alias: `VehicleWaypointPlaybackUseDefaultSpeed`
/// - C++ signature: `void VEHICLE_WAYPOINT_PLAYBACK_USE_DEFAULT_SPEED(Entity p0)`
#[doc(alias = "VEHICLE_WAYPOINT_PLAYBACK_USE_DEFAULT_SPEED")]
#[doc(alias = "VehicleWaypointPlaybackUseDefaultSpeed")]
#[inline]
pub fn vehicle_waypoint_playback_use_default_speed(p0: Entity) {
    invoke(0x2D7B769CA314DA58, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_GET_IS_AIMING` — Native ID `0xF2C2773992B8F9D5` (`inferred-medium`).
///
/// - FiveM Lua alias: `WaypointPlaybackGetIsAiming`
/// - C++ signature: `BOOL WAYPOINT_PLAYBACK_GET_IS_AIMING(Entity p0)`
#[doc(alias = "WAYPOINT_PLAYBACK_GET_IS_AIMING")]
#[doc(alias = "WaypointPlaybackGetIsAiming")]
#[inline]
pub fn waypoint_playback_get_is_aiming(p0: Entity) -> bool {
    invoke(0xF2C2773992B8F9D5, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_GET_IS_PAUSED` — Native ID `0x2BC0FE348FEC8A58` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackGetIsPaused`
/// - C++ signature: `BOOL WAYPOINT_PLAYBACK_GET_IS_PAUSED(Entity p0)`
#[doc(alias = "WAYPOINT_PLAYBACK_GET_IS_PAUSED")]
#[doc(alias = "WaypointPlaybackGetIsPaused")]
#[inline]
pub fn waypoint_playback_get_is_paused(p0: Entity) -> bool {
    invoke(0x2BC0FE348FEC8A58, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_OVERRIDE_SPEED` — Native ID `0x0587717A8282D4B8` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackOverrideSpeed`
/// - C++ signature: `void WAYPOINT_PLAYBACK_OVERRIDE_SPEED(Entity p0, float p1, BOOL p2, float p3, BOOL p4)`
#[doc(alias = "WAYPOINT_PLAYBACK_OVERRIDE_SPEED")]
#[doc(alias = "WaypointPlaybackOverrideSpeed")]
#[inline]
pub fn waypoint_playback_override_speed(p0: Entity, p1: f32, p2: bool, p3: f32, p4: bool) {
    invoke(0x0587717A8282D4B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_PAUSE` — Native ID `0x55F9012AF0CBDAB9` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackPause`
/// - C++ signature: `void WAYPOINT_PLAYBACK_PAUSE(Entity p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "WAYPOINT_PLAYBACK_PAUSE")]
#[doc(alias = "WaypointPlaybackPause")]
#[inline]
pub fn waypoint_playback_pause(p0: Entity, p1: bool, p2: bool, p3: bool) {
    invoke(0x55F9012AF0CBDAB9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_RESUME` — Native ID `0xB3AB82D2DBB08F37` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackResume`
/// - C++ signature: `void WAYPOINT_PLAYBACK_RESUME(Entity p0, BOOL p1, int p2, int p3)`
#[doc(alias = "WAYPOINT_PLAYBACK_RESUME")]
#[doc(alias = "WaypointPlaybackResume")]
#[inline]
pub fn waypoint_playback_resume(p0: Entity, p1: bool, p2: i32, p3: i32) {
    invoke(0xB3AB82D2DBB08F37, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_START_AIMING_AT_PED` — Native ID `0x83C662D6DF1CCF6C` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackStartAimingAtPed`
/// - C++ signature: `void WAYPOINT_PLAYBACK_START_AIMING_AT_PED(Entity p0, Entity p1, BOOL p2, float p3)`
#[doc(alias = "WAYPOINT_PLAYBACK_START_AIMING_AT_PED")]
#[doc(alias = "WaypointPlaybackStartAimingAtPed")]
#[inline]
pub fn waypoint_playback_start_aiming_at_ped(p0: Entity, p1: Entity, p2: bool, p3: f32) {
    invoke(0x83C662D6DF1CCF6C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_START_SHOOTING_AT_COORD` — Native ID `0x3362498EFA85DA30` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackStartShootingAtCoord`
/// - C++ signature: `void WAYPOINT_PLAYBACK_START_SHOOTING_AT_COORD(Entity p0, Vector3 p1, BOOL p2, Hash p3, float p4)`
#[doc(alias = "WAYPOINT_PLAYBACK_START_SHOOTING_AT_COORD")]
#[doc(alias = "WaypointPlaybackStartShootingAtCoord")]
#[inline]
pub fn waypoint_playback_start_shooting_at_coord(p0: Entity, p1: Vector3, p2: bool, p3: Hash, p4: f32) {
    invoke(0x3362498EFA85DA30, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_START_SHOOTING_AT_ENTITY` — Native ID `0xE3EE692DB50BA708` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackStartShootingAtEntity`
/// - C++ signature: `void WAYPOINT_PLAYBACK_START_SHOOTING_AT_ENTITY(Entity p0, Entity p1, BOOL p2, Hash p3, float p4)`
#[doc(alias = "WAYPOINT_PLAYBACK_START_SHOOTING_AT_ENTITY")]
#[doc(alias = "WaypointPlaybackStartShootingAtEntity")]
#[inline]
pub fn waypoint_playback_start_shooting_at_entity(p0: Entity, p1: Entity, p2: bool, p3: Hash, p4: f32) {
    invoke(0xE3EE692DB50BA708, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_START_SHOOTING_AT_PED` — Native ID `0xF07C6F2318F45846` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackStartShootingAtPed`
/// - C++ signature: `void WAYPOINT_PLAYBACK_START_SHOOTING_AT_PED(Entity p0, Entity p1, BOOL p2, Hash p3, float p4)`
#[doc(alias = "WAYPOINT_PLAYBACK_START_SHOOTING_AT_PED")]
#[doc(alias = "WaypointPlaybackStartShootingAtPed")]
#[inline]
pub fn waypoint_playback_start_shooting_at_ped(p0: Entity, p1: Entity, p2: bool, p3: Hash, p4: f32) {
    invoke(0xF07C6F2318F45846, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_STOP_AIMING_OR_SHOOTING` — Native ID `0x14471D15B8105FBF` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackStopAimingOrShooting`
/// - C++ signature: `void WAYPOINT_PLAYBACK_STOP_AIMING_OR_SHOOTING(Entity p0)`
#[doc(alias = "WAYPOINT_PLAYBACK_STOP_AIMING_OR_SHOOTING")]
#[doc(alias = "WaypointPlaybackStopAimingOrShooting")]
#[inline]
pub fn waypoint_playback_stop_aiming_or_shooting(p0: Entity) {
    invoke(0x14471D15B8105FBF, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::WAYPOINT_PLAYBACK_USE_DEFAULT_SPEED` — Native ID `0x4ED2F7FF9A6627CB` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointPlaybackUseDefaultSpeed`
/// - C++ signature: `void WAYPOINT_PLAYBACK_USE_DEFAULT_SPEED(Entity p0)`
#[doc(alias = "WAYPOINT_PLAYBACK_USE_DEFAULT_SPEED")]
#[doc(alias = "WaypointPlaybackUseDefaultSpeed")]
#[inline]
pub fn waypoint_playback_use_default_speed(p0: Entity) {
    invoke(0x4ED2F7FF9A6627CB, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::WAYPOINT_RECORDING_GET_CLOSEST_WAYPOINT` — Native ID `0xF7E0789049D65D67` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointRecordingGetClosestWaypoint`
/// - C++ signature: `BOOL WAYPOINT_RECORDING_GET_CLOSEST_WAYPOINT(int p0, Vector3 p1, Any p2, int p3, int p4)`
#[doc(alias = "WAYPOINT_RECORDING_GET_CLOSEST_WAYPOINT")]
#[doc(alias = "WaypointRecordingGetClosestWaypoint")]
#[inline]
pub fn waypoint_recording_get_closest_waypoint(p0: i32, p1: Vector3, p2: Any, p3: i32, p4: i32) -> bool {
    invoke(0xF7E0789049D65D67, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::WAYPOINT_RECORDING_GET_COORD` — Native ID `0xA36F4C9ED04768BF` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointRecordingGetCoord`
/// - C++ signature: `BOOL WAYPOINT_RECORDING_GET_COORD(int p0, int p1, Any p2)`
#[doc(alias = "WAYPOINT_RECORDING_GET_COORD")]
#[doc(alias = "WaypointRecordingGetCoord")]
#[inline]
pub fn waypoint_recording_get_coord(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xA36F4C9ED04768BF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::WAYPOINT_RECORDING_GET_NUM_POINTS` — Native ID `0xFE5F8DCBACBCACD3` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointRecordingGetNumPoints`
/// - C++ signature: `BOOL WAYPOINT_RECORDING_GET_NUM_POINTS(int p0, Any p1)`
#[doc(alias = "WAYPOINT_RECORDING_GET_NUM_POINTS")]
#[doc(alias = "WaypointRecordingGetNumPoints")]
#[inline]
pub fn waypoint_recording_get_num_points(p0: i32, p1: Any) -> bool {
    invoke(0xFE5F8DCBACBCACD3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::WAYPOINT_RECORDING_GET_SPEED_AT_POINT` — Native ID `0x43CC5356FFA9DD51` (`corroborated`).
///
/// - FiveM Lua alias: `WaypointRecordingGetSpeedAtPoint`
/// - C++ signature: `float WAYPOINT_RECORDING_GET_SPEED_AT_POINT(int p0, int p1)`
#[doc(alias = "WAYPOINT_RECORDING_GET_SPEED_AT_POINT")]
#[doc(alias = "WaypointRecordingGetSpeedAtPoint")]
#[inline]
pub fn waypoint_recording_get_speed_at_point(p0: i32, p1: i32) -> f32 {
    invoke(0x43CC5356FFA9DD51, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x004EEA922F2370BD` — Native ID `0x004EEA922F2370BD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x004EEA922F2370BD`
/// - C++ signature: `void _0x004EEA922F2370BD(Entity p0, float p1)`
#[doc(alias = "_0x004EEA922F2370BD")]
#[doc(alias = "N_0x004EEA922F2370BD")]
#[inline]
pub fn _0x004eea922f2370bd(p0: Entity, p1: f32) {
    invoke(0x004EEA922F2370BD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x028F05B3DB4CB0FA` — Native ID `0x028F05B3DB4CB0FA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x028F05B3DB4CB0FA`
/// - C++ signature: `void _0x028F05B3DB4CB0FA(int p0, int p1)`
#[doc(alias = "_0x028F05B3DB4CB0FA")]
#[doc(alias = "N_0x028F05B3DB4CB0FA")]
#[inline]
pub fn _0x028f05b3db4cb0fa(p0: i32, p1: i32) {
    invoke(0x028F05B3DB4CB0FA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x02E327438D4413F4` — Native ID `0x02E327438D4413F4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x02E327438D4413F4`
/// - C++ signature: `void _0x02E327438D4413F4(Entity p0, Entity p1, Entity p2, Vector3 p3, float p4, int p5, int p6, BOOL p7, BOOL p8, Vector3 p9)`
#[doc(alias = "_0x02E327438D4413F4")]
#[doc(alias = "N_0x02E327438D4413F4")]
#[inline]
pub fn _0x02e327438d4413f4(p0: Entity, p1: Entity, p2: Entity, p3: Vector3, p4: f32, p5: i32, p6: i32, p7: bool, p8: bool, p9: Vector3) {
    invoke(0x02E327438D4413F4, |args| {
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

/// `TASK::_0x03660B6150CC4169` — Native ID `0x03660B6150CC4169` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x03660B6150CC4169`
/// - C++ signature: `BOOL _0x03660B6150CC4169(Entity p0, BOOL p1, BOOL p2, int p3, BOOL p4)`
#[doc(alias = "_0x03660B6150CC4169")]
#[doc(alias = "N_0x03660B6150CC4169")]
#[inline]
pub fn _0x03660b6150cc4169(p0: Entity, p1: bool, p2: bool, p3: i32, p4: bool) -> bool {
    invoke(0x03660B6150CC4169, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_0x0550D1281090D5CA` — Native ID `0x0550D1281090D5CA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0550D1281090D5CA`
/// - C++ signature: `int _0x0550D1281090D5CA(Any p0)`
#[doc(alias = "_0x0550D1281090D5CA")]
#[doc(alias = "N_0x0550D1281090D5CA")]
#[inline]
pub fn _0x0550d1281090d5ca(p0: Any) -> i32 {
    invoke(0x0550D1281090D5CA, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x079672557DDCDDD8` — Native ID `0x079672557DDCDDD8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x079672557DDCDDD8`
/// - C++ signature: `int _0x079672557DDCDDD8(Any p0)`
#[doc(alias = "_0x079672557DDCDDD8")]
#[doc(alias = "N_0x079672557DDCDDD8")]
#[inline]
pub fn _0x079672557ddcddd8(p0: Any) -> i32 {
    invoke(0x079672557DDCDDD8, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x08C4045CB9167622` — Native ID `0x08C4045CB9167622` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x08C4045CB9167622`
/// - C++ signature: `void _0x08C4045CB9167622(int p0, int p1, BOOL p2)`
#[doc(alias = "_0x08C4045CB9167622")]
#[doc(alias = "N_0x08C4045CB9167622")]
#[inline]
pub fn _0x08c4045cb9167622(p0: i32, p1: i32, p2: bool) {
    invoke(0x08C4045CB9167622, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0x08D576189DCC9F68` — Native ID `0x08D576189DCC9F68` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x08D576189DCC9F68`
/// - C++ signature: `BOOL _0x08D576189DCC9F68(int p0, BOOL p1)`
#[doc(alias = "_0x08D576189DCC9F68")]
#[doc(alias = "N_0x08D576189DCC9F68")]
#[inline]
pub fn _0x08d576189dcc9f68(p0: i32, p1: bool) -> bool {
    invoke(0x08D576189DCC9F68, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x1003CB0EF3DBFA1A` — Native ID `0x1003CB0EF3DBFA1A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1003CB0EF3DBFA1A`
/// - C++ signature: `void _0x1003CB0EF3DBFA1A(Entity p0, float p1)`
#[doc(alias = "_0x1003CB0EF3DBFA1A")]
#[doc(alias = "N_0x1003CB0EF3DBFA1A")]
#[inline]
pub fn _0x1003cb0ef3dbfa1a(p0: Entity, p1: f32) {
    invoke(0x1003CB0EF3DBFA1A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x11C1D3EABE30EAC3` — Native ID `0x11C1D3EABE30EAC3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x11C1D3EABE30EAC3`
/// - C++ signature: `BOOL _0x11C1D3EABE30EAC3()`
#[doc(alias = "_0x11C1D3EABE30EAC3")]
#[doc(alias = "N_0x11C1D3EABE30EAC3")]
#[inline]
pub fn _0x11c1d3eabe30eac3() -> bool {
    invoke(0x11C1D3EABE30EAC3, |_| {})
}

/// `TASK::_0x1379A0B8ED06694C` — Native ID `0x1379A0B8ED06694C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1379A0B8ED06694C`
/// - C++ signature: `void _0x1379A0B8ED06694C(Entity p0, Entity p1, int p2, float p3)`
#[doc(alias = "_0x1379A0B8ED06694C")]
#[doc(alias = "N_0x1379A0B8ED06694C")]
#[inline]
pub fn _0x1379a0b8ed06694c(p0: Entity, p1: Entity, p2: i32, p3: f32) {
    invoke(0x1379A0B8ED06694C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0x142630B569C4048E` — Native ID `0x142630B569C4048E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x142630B569C4048E`
/// - C++ signature: `BOOL _0x142630B569C4048E()`
#[doc(alias = "_0x142630B569C4048E")]
#[doc(alias = "N_0x142630B569C4048E")]
#[inline]
pub fn _0x142630b569c4048e() -> bool {
    invoke(0x142630B569C4048E, |_| {})
}

/// `TASK::_0x147BAA06E0592E15` — Native ID `0x147BAA06E0592E15` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x147BAA06E0592E15`
/// - C++ signature: `void _0x147BAA06E0592E15()`
#[doc(alias = "_0x147BAA06E0592E15")]
#[doc(alias = "N_0x147BAA06E0592E15")]
#[inline]
pub fn _0x147baa06e0592e15() {
    invoke(0x147BAA06E0592E15, |_| {})
}

/// `TASK::_0x152651B84D5E9BBB` — Native ID `0x152651B84D5E9BBB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x152651B84D5E9BBB`
/// - C++ signature: `void _0x152651B84D5E9BBB(Entity p0, Vector3 p1, Entity p2, float p3, float p4, int p5, int p6, Hash p7, Entity p8)`
#[doc(alias = "_0x152651B84D5E9BBB")]
#[doc(alias = "N_0x152651B84D5E9BBB")]
#[inline]
pub fn _0x152651b84d5e9bbb(p0: Entity, p1: Vector3, p2: Entity, p3: f32, p4: f32, p5: i32, p6: i32, p7: Hash, p8: Entity) {
    invoke(0x152651B84D5E9BBB, |args| {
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

/// `TASK::_0x1787362C8E3DD9D5` — Native ID `0x1787362C8E3DD9D5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1787362C8E3DD9D5`
/// - C++ signature: `void _0x1787362C8E3DD9D5(Entity p0, Any p1)`
#[doc(alias = "_0x1787362C8E3DD9D5")]
#[doc(alias = "N_0x1787362C8E3DD9D5")]
#[inline]
pub fn _0x1787362c8e3dd9d5(p0: Entity, p1: Any) {
    invoke(0x1787362C8E3DD9D5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x18C6D4AAB7600333` — Native ID `0x18C6D4AAB7600333` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x18C6D4AAB7600333`
/// - C++ signature: `void _0x18C6D4AAB7600333(Entity p0, Entity p1, BOOL p2, BOOL p3, float p4, float p5, Any p6, float p7, float p8, float p9, float p10, int p11, Entity p12)`
#[doc(alias = "_0x18C6D4AAB7600333")]
#[doc(alias = "N_0x18C6D4AAB7600333")]
#[inline]
pub fn _0x18c6d4aab7600333(p0: Entity, p1: Entity, p2: bool, p3: bool, p4: f32, p5: f32, p6: Any, p7: f32, p8: f32, p9: f32, p10: f32, p11: i32, p12: Entity) {
    invoke(0x18C6D4AAB7600333, |args| {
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

/// `TASK::_0x19790927DA74AB5D` — Native ID `0x19790927DA74AB5D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x19790927DA74AB5D`
/// - C++ signature: `void _0x19790927DA74AB5D(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x19790927DA74AB5D")]
#[doc(alias = "N_0x19790927DA74AB5D")]
#[inline]
pub fn _0x19790927da74ab5d(p0: Entity, p1: i32, p2: bool) {
    invoke(0x19790927DA74AB5D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0x1AAE83F90616AE5E` — Native ID `0x1AAE83F90616AE5E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1AAE83F90616AE5E`
/// - C++ signature: `void _0x1AAE83F90616AE5E()`
#[doc(alias = "_0x1AAE83F90616AE5E")]
#[doc(alias = "N_0x1AAE83F90616AE5E")]
#[inline]
pub fn _0x1aae83f90616ae5e() {
    invoke(0x1AAE83F90616AE5E, |_| {})
}

/// `TASK::_0x1DA56D83E2C2BCFF` — Native ID `0x1DA56D83E2C2BCFF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1DA56D83E2C2BCFF`
/// - C++ signature: `void _0x1DA56D83E2C2BCFF(Entity p0, Vector3 p1, int p2, Vector3 p3, Any p4, float p5, int p6, Entity p7)`
#[doc(alias = "_0x1DA56D83E2C2BCFF")]
#[doc(alias = "N_0x1DA56D83E2C2BCFF")]
#[inline]
pub fn _0x1da56d83e2c2bcff(p0: Entity, p1: Vector3, p2: i32, p3: Vector3, p4: Any, p5: f32, p6: i32, p7: Entity) {
    invoke(0x1DA56D83E2C2BCFF, |args| {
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

/// `TASK::_0x204C99396C7344D9` — Native ID `0x204C99396C7344D9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x204C99396C7344D9`
/// - C++ signature: `void _0x204C99396C7344D9(Entity p0, Entity p1, BOOL p2, float p3, float p4, float p5)`
#[doc(alias = "_0x204C99396C7344D9")]
#[doc(alias = "N_0x204C99396C7344D9")]
#[inline]
pub fn _0x204c99396c7344d9(p0: Entity, p1: Entity, p2: bool, p3: f32, p4: f32, p5: f32) {
    invoke(0x204C99396C7344D9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_0x20A01C981840D3DE` — Native ID `0x20A01C981840D3DE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x20A01C981840D3DE`
/// - C++ signature: `void _0x20A01C981840D3DE(Entity p0, float p1)`
#[doc(alias = "_0x20A01C981840D3DE")]
#[doc(alias = "N_0x20A01C981840D3DE")]
#[inline]
pub fn _0x20a01c981840d3de(p0: Entity, p1: f32) {
    invoke(0x20A01C981840D3DE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x20B4D7A044EE231D` — Native ID `0x20B4D7A044EE231D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x20B4D7A044EE231D`
/// - C++ signature: `Entity _0x20B4D7A044EE231D(Entity p0)`
#[doc(alias = "_0x20B4D7A044EE231D")]
#[doc(alias = "N_0x20B4D7A044EE231D")]
#[inline]
pub fn _0x20b4d7a044ee231d(p0: Entity) -> Entity {
    invoke(0x20B4D7A044EE231D, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x21B3BCF476A90367` — Native ID `0x21B3BCF476A90367` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x21B3BCF476A90367`
/// - C++ signature: `void _0x21B3BCF476A90367(Entity p0, int p1)`
#[doc(alias = "_0x21B3BCF476A90367")]
#[doc(alias = "N_0x21B3BCF476A90367")]
#[inline]
pub fn _0x21b3bcf476a90367(p0: Entity, p1: i32) {
    invoke(0x21B3BCF476A90367, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x22A0B8AD97FCFB23` — Native ID `0x22A0B8AD97FCFB23` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x22A0B8AD97FCFB23`
/// - C++ signature: `void _0x22A0B8AD97FCFB23(Any p0)`
#[doc(alias = "_0x22A0B8AD97FCFB23")]
#[doc(alias = "N_0x22A0B8AD97FCFB23")]
#[inline]
pub fn _0x22a0b8ad97fcfb23(p0: Any) {
    invoke(0x22A0B8AD97FCFB23, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x2532048ECA2A8720` — Native ID `0x2532048ECA2A8720` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2532048ECA2A8720`
/// - C++ signature: `void _0x2532048ECA2A8720(Entity p0, Entity p1, Vector3 p2, float p3, float p4, int p5, int p6, Hash p7)`
#[doc(alias = "_0x2532048ECA2A8720")]
#[doc(alias = "N_0x2532048ECA2A8720")]
#[inline]
pub fn _0x2532048eca2a8720(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: f32, p5: i32, p6: i32, p7: Hash) {
    invoke(0x2532048ECA2A8720, |args| {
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

/// `TASK::_0x257073C642C90323` — Native ID `0x257073C642C90323` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x257073C642C90323`
/// - C++ signature: `BOOL _0x257073C642C90323(int p0, Vector3 p1, int p2)`
#[doc(alias = "_0x257073C642C90323")]
#[doc(alias = "N_0x257073C642C90323")]
#[inline]
pub fn _0x257073c642c90323(p0: i32, p1: Vector3, p2: i32) -> bool {
    invoke(0x257073C642C90323, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0x26DCE7A7FFB4EFE4` — Native ID `0x26DCE7A7FFB4EFE4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x26DCE7A7FFB4EFE4`
/// - C++ signature: `BOOL _0x26DCE7A7FFB4EFE4(Entity p0, Any p1, int p2, Any p3, Any p4)`
#[doc(alias = "_0x26DCE7A7FFB4EFE4")]
#[doc(alias = "N_0x26DCE7A7FFB4EFE4")]
#[inline]
pub fn _0x26dce7a7ffb4efe4(p0: Entity, p1: Any, p2: i32, p3: Any, p4: Any) -> bool {
    invoke(0x26DCE7A7FFB4EFE4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_0x2C6E0E183E98C78F` — Native ID `0x2C6E0E183E98C78F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2C6E0E183E98C78F`
/// - C++ signature: `void _0x2C6E0E183E98C78F(int p0)`
#[doc(alias = "_0x2C6E0E183E98C78F")]
#[doc(alias = "N_0x2C6E0E183E98C78F")]
#[inline]
pub fn _0x2c6e0e183e98c78f(p0: i32) {
    invoke(0x2C6E0E183E98C78F, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x2CADEF1668B9A779` — Native ID `0x2CADEF1668B9A779` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2CADEF1668B9A779`
/// - C++ signature: `void _0x2CADEF1668B9A779(Entity p0, Entity p1, Entity p2, float p3, float p4, int p5, int p6, Hash p7)`
#[doc(alias = "_0x2CADEF1668B9A779")]
#[doc(alias = "N_0x2CADEF1668B9A779")]
#[inline]
pub fn _0x2cadef1668b9a779(p0: Entity, p1: Entity, p2: Entity, p3: f32, p4: f32, p5: i32, p6: i32, p7: Hash) {
    invoke(0x2CADEF1668B9A779, |args| {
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

/// `TASK::_0x31226DE2E6DC2476` — Native ID `0x31226DE2E6DC2476` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x31226DE2E6DC2476`
/// - C++ signature: `int _0x31226DE2E6DC2476(Entity p0, BOOL p1)`
#[doc(alias = "_0x31226DE2E6DC2476")]
#[doc(alias = "N_0x31226DE2E6DC2476")]
#[inline]
pub fn _0x31226de2e6dc2476(p0: Entity, p1: bool) -> i32 {
    invoke(0x31226DE2E6DC2476, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x333B03B7D4BE2E66` — Native ID `0x333B03B7D4BE2E66` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x333B03B7D4BE2E66`
/// - C++ signature: `Hash _0x333B03B7D4BE2E66(int p0, int p1)`
#[doc(alias = "_0x333B03B7D4BE2E66")]
#[doc(alias = "N_0x333B03B7D4BE2E66")]
#[inline]
pub fn _0x333b03b7d4be2e66(p0: i32, p1: i32) -> Hash {
    invoke(0x333B03B7D4BE2E66, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x36B0DA5231CFE40B` — Native ID `0x36B0DA5231CFE40B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x36B0DA5231CFE40B`
/// - C++ signature: `BOOL _0x36B0DA5231CFE40B(Entity p0, Any p1, int p2, BOOL p3)`
#[doc(alias = "_0x36B0DA5231CFE40B")]
#[doc(alias = "N_0x36B0DA5231CFE40B")]
#[inline]
pub fn _0x36b0da5231cfe40b(p0: Entity, p1: Any, p2: i32, p3: bool) -> bool {
    invoke(0x36B0DA5231CFE40B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0x393BD1B3CEC6C703` — Native ID `0x393BD1B3CEC6C703` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x393BD1B3CEC6C703`
/// - C++ signature: `void _0x393BD1B3CEC6C703(Entity p0, Entity p1, int p2, int p3, BOOL p4, BOOL p5)`
#[doc(alias = "_0x393BD1B3CEC6C703")]
#[doc(alias = "N_0x393BD1B3CEC6C703")]
#[inline]
pub fn _0x393bd1b3cec6c703(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: bool, p5: bool) {
    invoke(0x393BD1B3CEC6C703, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_0x3C43E9F6C5800962` — Native ID `0x3C43E9F6C5800962` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3C43E9F6C5800962`
/// - C++ signature: `BOOL _0x3C43E9F6C5800962(Any p0)`
#[doc(alias = "_0x3C43E9F6C5800962")]
#[doc(alias = "N_0x3C43E9F6C5800962")]
#[inline]
pub fn _0x3c43e9f6c5800962(p0: Any) -> bool {
    invoke(0x3C43E9F6C5800962, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x3DDECB7038C26DBE` — Native ID `0x3DDECB7038C26DBE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3DDECB7038C26DBE`
/// - C++ signature: `void _0x3DDECB7038C26DBE(Entity p0, Any p1)`
#[doc(alias = "_0x3DDECB7038C26DBE")]
#[doc(alias = "N_0x3DDECB7038C26DBE")]
#[inline]
pub fn _0x3ddecb7038c26dbe(p0: Entity, p1: Any) {
    invoke(0x3DDECB7038C26DBE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x3DEF4CA9E27DFDD0` — Native ID `0x3DEF4CA9E27DFDD0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3DEF4CA9E27DFDD0`
/// - C++ signature: `void _0x3DEF4CA9E27DFDD0()`
#[doc(alias = "_0x3DEF4CA9E27DFDD0")]
#[doc(alias = "N_0x3DEF4CA9E27DFDD0")]
#[inline]
pub fn _0x3def4ca9e27dfdd0() {
    invoke(0x3DEF4CA9E27DFDD0, |_| {})
}

/// `TASK::_0x42DF04CF8F2D2B40` — Native ID `0x42DF04CF8F2D2B40` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x42DF04CF8F2D2B40`
/// - C++ signature: `void _0x42DF04CF8F2D2B40(Entity p0, Entity p1, float p2, float p3)`
#[doc(alias = "_0x42DF04CF8F2D2B40")]
#[doc(alias = "N_0x42DF04CF8F2D2B40")]
#[inline]
pub fn _0x42df04cf8f2d2b40(p0: Entity, p1: Entity, p2: f32, p3: f32) {
    invoke(0x42DF04CF8F2D2B40, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0x43ACC5F135472E82` — Native ID `0x43ACC5F135472E82` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x43ACC5F135472E82`
/// - C++ signature: `void _0x43ACC5F135472E82(int p0)`
#[doc(alias = "_0x43ACC5F135472E82")]
#[doc(alias = "N_0x43ACC5F135472E82")]
#[inline]
pub fn _0x43acc5f135472e82(p0: i32) {
    invoke(0x43ACC5F135472E82, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x43D5F41AED047FF0` — Native ID `0x43D5F41AED047FF0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x43D5F41AED047FF0`
/// - C++ signature: `void _0x43D5F41AED047FF0(float p0, float p1, float p2, int p3)`
#[doc(alias = "_0x43D5F41AED047FF0")]
#[doc(alias = "N_0x43D5F41AED047FF0")]
#[inline]
pub fn _0x43d5f41aed047ff0(p0: f32, p1: f32, p2: f32, p3: i32) {
    invoke(0x43D5F41AED047FF0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0x44726F38EDF74992` — Native ID `0x44726F38EDF74992` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x44726F38EDF74992`
/// - C++ signature: `void _0x44726F38EDF74992(Entity p0, Hash p1)`
#[doc(alias = "_0x44726F38EDF74992")]
#[doc(alias = "N_0x44726F38EDF74992")]
#[inline]
pub fn _0x44726f38edf74992(p0: Entity, p1: Hash) {
    invoke(0x44726F38EDF74992, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x45F6FB2EF464C2C6` — Native ID `0x45F6FB2EF464C2C6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x45F6FB2EF464C2C6`
/// - C++ signature: `void _0x45F6FB2EF464C2C6(Entity p0, Entity p1, float p2, Hash p3, Vector3 p4, Vector3 p5, float p6, float p7, float p8, float p9, BOOL p10)`
#[doc(alias = "_0x45F6FB2EF464C2C6")]
#[doc(alias = "N_0x45F6FB2EF464C2C6")]
#[inline]
pub fn _0x45f6fb2ef464c2c6(p0: Entity, p1: Entity, p2: f32, p3: Hash, p4: Vector3, p5: Vector3, p6: f32, p7: f32, p8: f32, p9: f32, p10: bool) {
    invoke(0x45F6FB2EF464C2C6, |args| {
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

/// `TASK::_0x485347F7F7732E64` — Native ID `0x485347F7F7732E64` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x485347F7F7732E64`
/// - C++ signature: `BOOL _0x485347F7F7732E64(Entity p0, Any p1)`
#[doc(alias = "_0x485347F7F7732E64")]
#[doc(alias = "N_0x485347F7F7732E64")]
#[inline]
pub fn _0x485347f7f7732e64(p0: Entity, p1: Any) -> bool {
    invoke(0x485347F7F7732E64, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x49303FCBD8C84B2C` — Native ID `0x49303FCBD8C84B2C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x49303FCBD8C84B2C`
/// - C++ signature: `void _0x49303FCBD8C84B2C(Entity p0, Vector3 p1, float p2, int p3, int p4, float p5)`
#[doc(alias = "_0x49303FCBD8C84B2C")]
#[doc(alias = "N_0x49303FCBD8C84B2C")]
#[inline]
pub fn _0x49303fcbd8c84b2c(p0: Entity, p1: Vector3, p2: f32, p3: i32, p4: i32, p5: f32) {
    invoke(0x49303FCBD8C84B2C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_0x4CA70A8B038A94FB` — Native ID `0x4CA70A8B038A94FB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4CA70A8B038A94FB`
/// - C++ signature: `void _0x4CA70A8B038A94FB(Entity p0, Vector3 p1)`
#[doc(alias = "_0x4CA70A8B038A94FB")]
#[doc(alias = "N_0x4CA70A8B038A94FB")]
#[inline]
pub fn _0x4ca70a8b038a94fb(p0: Entity, p1: Vector3) {
    invoke(0x4CA70A8B038A94FB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x4D0BFDB9EB2EF3F4` — Native ID `0x4D0BFDB9EB2EF3F4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4D0BFDB9EB2EF3F4`
/// - C++ signature: `BOOL _0x4D0BFDB9EB2EF3F4()`
#[doc(alias = "_0x4D0BFDB9EB2EF3F4")]
#[doc(alias = "N_0x4D0BFDB9EB2EF3F4")]
#[inline]
pub fn _0x4d0bfdb9eb2ef3f4() -> bool {
    invoke(0x4D0BFDB9EB2EF3F4, |_| {})
}

/// `TASK::_0x4DD86ACDC0807F1A` — Native ID `0x4DD86ACDC0807F1A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4DD86ACDC0807F1A`
/// - C++ signature: `BOOL _0x4DD86ACDC0807F1A()`
#[doc(alias = "_0x4DD86ACDC0807F1A")]
#[doc(alias = "N_0x4DD86ACDC0807F1A")]
#[inline]
pub fn _0x4dd86acdc0807f1a() -> bool {
    invoke(0x4DD86ACDC0807F1A, |_| {})
}

/// `TASK::_0x4ED3FB8C7EAA94AF` — Native ID `0x4ED3FB8C7EAA94AF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4ED3FB8C7EAA94AF`
/// - C++ signature: `BOOL _0x4ED3FB8C7EAA94AF(Entity p0)`
#[doc(alias = "_0x4ED3FB8C7EAA94AF")]
#[doc(alias = "N_0x4ED3FB8C7EAA94AF")]
#[inline]
pub fn _0x4ed3fb8c7eaa94af(p0: Entity) -> bool {
    invoke(0x4ED3FB8C7EAA94AF, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x523FF6AA89343261` — Native ID `0x523FF6AA89343261` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x523FF6AA89343261`
/// - C++ signature: `void _0x523FF6AA89343261()`
#[doc(alias = "_0x523FF6AA89343261")]
#[doc(alias = "N_0x523FF6AA89343261")]
#[inline]
pub fn _0x523ff6aa89343261() {
    invoke(0x523FF6AA89343261, |_| {})
}

/// `TASK::_0x54D905CE96338FCF` — Native ID `0x54D905CE96338FCF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x54D905CE96338FCF`
/// - C++ signature: `void _0x54D905CE96338FCF(Entity p0, BOOL p1, float p2, Vector3 p3, Entity p4, float p5, float p6)`
#[doc(alias = "_0x54D905CE96338FCF")]
#[doc(alias = "N_0x54D905CE96338FCF")]
#[inline]
pub fn _0x54d905ce96338fcf(p0: Entity, p1: bool, p2: f32, p3: Vector3, p4: Entity, p5: f32, p6: f32) {
    invoke(0x54D905CE96338FCF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_0x54FFAD20089058F9` — Native ID `0x54FFAD20089058F9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x54FFAD20089058F9`
/// - C++ signature: `void _0x54FFAD20089058F9(Entity p0, int p1, int p2)`
#[doc(alias = "_0x54FFAD20089058F9")]
#[doc(alias = "N_0x54FFAD20089058F9")]
#[inline]
pub fn _0x54ffad20089058f9(p0: Entity, p1: i32, p2: i32) {
    invoke(0x54FFAD20089058F9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0x5680856F01EE7C7F` — Native ID `0x5680856F01EE7C7F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5680856F01EE7C7F`
/// - C++ signature: `BOOL _0x5680856F01EE7C7F(Entity p0, Any p1)`
#[doc(alias = "_0x5680856F01EE7C7F")]
#[doc(alias = "N_0x5680856F01EE7C7F")]
#[inline]
pub fn _0x5680856f01ee7c7f(p0: Entity, p1: Any) -> bool {
    invoke(0x5680856F01EE7C7F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x56AB15273612967B` — Native ID `0x56AB15273612967B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x56AB15273612967B`
/// - C++ signature: `void _0x56AB15273612967B(int p0, int p1, int p2)`
#[doc(alias = "_0x56AB15273612967B")]
#[doc(alias = "N_0x56AB15273612967B")]
#[inline]
pub fn _0x56ab15273612967b(p0: i32, p1: i32, p2: i32) {
    invoke(0x56AB15273612967B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0x590A808DDABEEE4A` — Native ID `0x590A808DDABEEE4A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x590A808DDABEEE4A`
/// - C++ signature: `void _0x590A808DDABEEE4A(Entity p0, Entity p1, BOOL p2, float p3)`
#[doc(alias = "_0x590A808DDABEEE4A")]
#[doc(alias = "N_0x590A808DDABEEE4A")]
#[inline]
pub fn _0x590a808ddabeee4a(p0: Entity, p1: Entity, p2: bool, p3: f32) {
    invoke(0x590A808DDABEEE4A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0x593B20376E51EA4A` — Native ID `0x593B20376E51EA4A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x593B20376E51EA4A`
/// - C++ signature: `void _0x593B20376E51EA4A(Entity p0, Entity p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, Any p13, Any p14, Any p15, Any p16, Any p17, Entity p18, Any p19, Any p20)`
#[doc(alias = "_0x593B20376E51EA4A")]
#[doc(alias = "N_0x593B20376E51EA4A")]
#[inline]
pub fn _0x593b20376e51ea4a(p0: Entity, p1: Entity, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: Any, p14: Any, p15: Any, p16: Any, p17: Any, p18: Entity, p19: Any, p20: Any) {
    invoke(0x593B20376E51EA4A, |args| {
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
    })
}

/// `TASK::_0x5A6D974A56FD1096` — Native ID `0x5A6D974A56FD1096` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5A6D974A56FD1096`
/// - C++ signature: `void _0x5A6D974A56FD1096(Entity p0)`
#[doc(alias = "_0x5A6D974A56FD1096")]
#[doc(alias = "N_0x5A6D974A56FD1096")]
#[inline]
pub fn _0x5a6d974a56fd1096(p0: Entity) {
    invoke(0x5A6D974A56FD1096, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x5BECFEAEC355D2C9` — Native ID `0x5BECFEAEC355D2C9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5BECFEAEC355D2C9`
/// - C++ signature: `void _0x5BECFEAEC355D2C9(Entity p0, Entity p1, BOOL p2, float p3)`
#[doc(alias = "_0x5BECFEAEC355D2C9")]
#[doc(alias = "N_0x5BECFEAEC355D2C9")]
#[inline]
pub fn _0x5becfeaec355d2c9(p0: Entity, p1: Entity, p2: bool, p3: f32) {
    invoke(0x5BECFEAEC355D2C9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0x5CDA93460596EBD1` — Native ID `0x5CDA93460596EBD1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5CDA93460596EBD1`
/// - C++ signature: `void _0x5CDA93460596EBD1(Entity p0, int p1)`
#[doc(alias = "_0x5CDA93460596EBD1")]
#[doc(alias = "N_0x5CDA93460596EBD1")]
#[inline]
pub fn _0x5cda93460596ebd1(p0: Entity, p1: i32) {
    invoke(0x5CDA93460596EBD1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x5EBD4F93250CD485` — Native ID `0x5EBD4F93250CD485` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5EBD4F93250CD485`
/// - C++ signature: `int _0x5EBD4F93250CD485(Entity p0)`
#[doc(alias = "_0x5EBD4F93250CD485")]
#[doc(alias = "N_0x5EBD4F93250CD485")]
#[inline]
pub fn _0x5ebd4f93250cd485(p0: Entity) -> i32 {
    invoke(0x5EBD4F93250CD485, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x6031E80E0CB40FCC` — Native ID `0x6031E80E0CB40FCC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6031E80E0CB40FCC`
/// - C++ signature: `void _0x6031E80E0CB40FCC(Entity p0, Entity p1, Entity p2, float p3, Hash p4, float p5)`
#[doc(alias = "_0x6031E80E0CB40FCC")]
#[doc(alias = "N_0x6031E80E0CB40FCC")]
#[inline]
pub fn _0x6031e80e0cb40fcc(p0: Entity, p1: Entity, p2: Entity, p3: f32, p4: Hash, p5: f32) {
    invoke(0x6031E80E0CB40FCC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_0x62B93B18D3732493` — Native ID `0x62B93B18D3732493` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x62B93B18D3732493`
/// - C++ signature: `void _0x62B93B18D3732493(Entity p0, Any p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x62B93B18D3732493")]
#[doc(alias = "N_0x62B93B18D3732493")]
#[inline]
pub fn _0x62b93b18d3732493(p0: Entity, p1: Any, p2: bool, p3: bool) {
    invoke(0x62B93B18D3732493, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0x634900612E798E5C` — Native ID `0x634900612E798E5C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x634900612E798E5C`
/// - C++ signature: `void _0x634900612E798E5C()`
#[doc(alias = "_0x634900612E798E5C")]
#[doc(alias = "N_0x634900612E798E5C")]
#[inline]
pub fn _0x634900612e798e5c() {
    invoke(0x634900612E798E5C, |_| {})
}

/// `TASK::_0x6387B378476E7A0A` — Native ID `0x6387B378476E7A0A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6387B378476E7A0A`
/// - C++ signature: `void _0x6387B378476E7A0A(Entity p0, Entity p1, int p2, Vector3 p3, Any p4, float p5, int p6, Entity p7)`
#[doc(alias = "_0x6387B378476E7A0A")]
#[doc(alias = "N_0x6387B378476E7A0A")]
#[inline]
pub fn _0x6387b378476e7a0a(p0: Entity, p1: Entity, p2: i32, p3: Vector3, p4: Any, p5: f32, p6: i32, p7: Entity) {
    invoke(0x6387B378476E7A0A, |args| {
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

/// `TASK::_0x63FDF019F2DF4564` — Native ID `0x63FDF019F2DF4564` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x63FDF019F2DF4564`
/// - C++ signature: `void _0x63FDF019F2DF4564(int p0)`
#[doc(alias = "_0x63FDF019F2DF4564")]
#[doc(alias = "N_0x63FDF019F2DF4564")]
#[inline]
pub fn _0x63fdf019f2df4564(p0: i32) {
    invoke(0x63FDF019F2DF4564, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x6670D09317835129` — Native ID `0x6670D09317835129` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6670D09317835129`
/// - C++ signature: `void _0x6670D09317835129(Entity p0, float p1)`
#[doc(alias = "_0x6670D09317835129")]
#[doc(alias = "N_0x6670D09317835129")]
#[inline]
pub fn _0x6670d09317835129(p0: Entity, p1: f32) {
    invoke(0x6670D09317835129, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x6674573ADCBC327A` — Native ID `0x6674573ADCBC327A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6674573ADCBC327A`
/// - C++ signature: `void _0x6674573ADCBC327A(BOOL p0)`
#[doc(alias = "_0x6674573ADCBC327A")]
#[doc(alias = "N_0x6674573ADCBC327A")]
#[inline]
pub fn _0x6674573adcbc327a(p0: bool) {
    invoke(0x6674573ADCBC327A, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x6A8C223DC7097FB8` — Native ID `0x6A8C223DC7097FB8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A8C223DC7097FB8`
/// - C++ signature: `BOOL _0x6A8C223DC7097FB8(int p0, int p1)`
#[doc(alias = "_0x6A8C223DC7097FB8")]
#[doc(alias = "N_0x6A8C223DC7097FB8")]
#[inline]
pub fn _0x6a8c223dc7097fb8(p0: i32, p1: i32) -> bool {
    invoke(0x6A8C223DC7097FB8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x6C140CF048131153` — Native ID `0x6C140CF048131153` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6C140CF048131153`
/// - C++ signature: `void _0x6C140CF048131153(Entity p0)`
#[doc(alias = "_0x6C140CF048131153")]
#[doc(alias = "N_0x6C140CF048131153")]
#[inline]
pub fn _0x6c140cf048131153(p0: Entity) {
    invoke(0x6C140CF048131153, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x6E0415B22141DB98` — Native ID `0x6E0415B22141DB98` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6E0415B22141DB98`
/// - C++ signature: `void _0x6E0415B22141DB98(int p0)`
#[doc(alias = "_0x6E0415B22141DB98")]
#[doc(alias = "N_0x6E0415B22141DB98")]
#[inline]
pub fn _0x6e0415b22141db98(p0: i32) {
    invoke(0x6E0415B22141DB98, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x715BFA1C508041A0` — Native ID `0x715BFA1C508041A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x715BFA1C508041A0`
/// - C++ signature: `BOOL _0x715BFA1C508041A0(Entity p0)`
#[doc(alias = "_0x715BFA1C508041A0")]
#[doc(alias = "N_0x715BFA1C508041A0")]
#[inline]
pub fn _0x715bfa1c508041a0(p0: Entity) -> bool {
    invoke(0x715BFA1C508041A0, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x71D00491649F6893` — Native ID `0x71D00491649F6893` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x71D00491649F6893`
/// - C++ signature: `void _0x71D00491649F6893(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x71D00491649F6893")]
#[doc(alias = "N_0x71D00491649F6893")]
#[inline]
pub fn _0x71d00491649f6893(p0: Entity, p1: i32, p2: bool) {
    invoke(0x71D00491649F6893, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0x72E5B1FD17513080` — Native ID `0x72E5B1FD17513080` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x72E5B1FD17513080`
/// - C++ signature: `int _0x72E5B1FD17513080(Entity p0)`
#[doc(alias = "_0x72E5B1FD17513080")]
#[doc(alias = "N_0x72E5B1FD17513080")]
#[inline]
pub fn _0x72e5b1fd17513080(p0: Entity) -> i32 {
    invoke(0x72E5B1FD17513080, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x738FA490DB1C35C1` — Native ID `0x738FA490DB1C35C1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x738FA490DB1C35C1`
/// - C++ signature: `void _0x738FA490DB1C35C1(Entity p0, BOOL p1)`
#[doc(alias = "_0x738FA490DB1C35C1")]
#[doc(alias = "N_0x738FA490DB1C35C1")]
#[inline]
pub fn _0x738fa490db1c35c1(p0: Entity, p1: bool) {
    invoke(0x738FA490DB1C35C1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x73B08EDD443F0130` — Native ID `0x73B08EDD443F0130` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x73B08EDD443F0130`
/// - C++ signature: `void _0x73B08EDD443F0130(Entity p0, BOOL p1, BOOL p2, BOOL p3, BOOL p4, BOOL p5)`
#[doc(alias = "_0x73B08EDD443F0130")]
#[doc(alias = "N_0x73B08EDD443F0130")]
#[inline]
pub fn _0x73b08edd443f0130(p0: Entity, p1: bool, p2: bool, p3: bool, p4: bool, p5: bool) {
    invoke(0x73B08EDD443F0130, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_0x7446FD70077FF260` — Native ID `0x7446FD70077FF260` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7446FD70077FF260`
/// - C++ signature: `BOOL _0x7446FD70077FF260(Entity p0, Any p1)`
#[doc(alias = "_0x7446FD70077FF260")]
#[doc(alias = "N_0x7446FD70077FF260")]
#[inline]
pub fn _0x7446fd70077ff260(p0: Entity, p1: Any) -> bool {
    invoke(0x7446FD70077FF260, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x76399274BA3EB397` — Native ID `0x76399274BA3EB397` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x76399274BA3EB397`
/// - C++ signature: `void _0x76399274BA3EB397(int p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x76399274BA3EB397")]
#[doc(alias = "N_0x76399274BA3EB397")]
#[inline]
pub fn _0x76399274ba3eb397(p0: i32, p1: bool, p2: bool) {
    invoke(0x76399274BA3EB397, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0x794E332BFAC1C285` — Native ID `0x794E332BFAC1C285` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x794E332BFAC1C285`
/// - C++ signature: `void _0x794E332BFAC1C285(Entity p0, Any p1, Any p2, int p3, BOOL p4, int p5, Any p6)`
#[doc(alias = "_0x794E332BFAC1C285")]
#[doc(alias = "N_0x794E332BFAC1C285")]
#[inline]
pub fn _0x794e332bfac1c285(p0: Entity, p1: Any, p2: Any, p3: i32, p4: bool, p5: i32, p6: Any) {
    invoke(0x794E332BFAC1C285, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_0x7A6DF518FE8F00DA` — Native ID `0x7A6DF518FE8F00DA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7A6DF518FE8F00DA`
/// - C++ signature: `void _0x7A6DF518FE8F00DA(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "_0x7A6DF518FE8F00DA")]
#[doc(alias = "N_0x7A6DF518FE8F00DA")]
#[inline]
pub fn _0x7a6df518fe8f00da(p0: Entity, p1: Vector3, p2: f32) {
    invoke(0x7A6DF518FE8F00DA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0x7B1CA18912F391E0` — Native ID `0x7B1CA18912F391E0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7B1CA18912F391E0`
/// - C++ signature: `Hash _0x7B1CA18912F391E0(Entity p0)`
#[doc(alias = "_0x7B1CA18912F391E0")]
#[doc(alias = "N_0x7B1CA18912F391E0")]
#[inline]
pub fn _0x7b1ca18912f391e0(p0: Entity) -> Hash {
    invoke(0x7B1CA18912F391E0, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x7BB997E1B75ED3F8` — Native ID `0x7BB997E1B75ED3F8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7BB997E1B75ED3F8`
/// - C++ signature: `void _0x7BB997E1B75ED3F8(Entity p0, int p1)`
#[doc(alias = "_0x7BB997E1B75ED3F8")]
#[doc(alias = "N_0x7BB997E1B75ED3F8")]
#[inline]
pub fn _0x7bb997e1b75ed3f8(p0: Entity, p1: i32) {
    invoke(0x7BB997E1B75ED3F8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x7BBFF09D6FE42966` — Native ID `0x7BBFF09D6FE42966` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7BBFF09D6FE42966`
/// - C++ signature: `void _0x7BBFF09D6FE42966(Entity p0, Entity p1, BOOL p2, int p3, float p4, float p5, float p6, float p7, int p8)`
#[doc(alias = "_0x7BBFF09D6FE42966")]
#[doc(alias = "N_0x7BBFF09D6FE42966")]
#[inline]
pub fn _0x7bbff09d6fe42966(p0: Entity, p1: Entity, p2: bool, p3: i32, p4: f32, p5: f32, p6: f32, p7: f32, p8: i32) {
    invoke(0x7BBFF09D6FE42966, |args| {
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

/// `TASK::_0x80F03F9F84F9BF26` — Native ID `0x80F03F9F84F9BF26` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x80F03F9F84F9BF26`
/// - C++ signature: `void _0x80F03F9F84F9BF26(float p0, BOOL p1)`
#[doc(alias = "_0x80F03F9F84F9BF26")]
#[doc(alias = "N_0x80F03F9F84F9BF26")]
#[inline]
pub fn _0x80f03f9f84f9bf26(p0: f32, p1: bool) {
    invoke(0x80F03F9F84F9BF26, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x85C1827BF34DD7A0` — Native ID `0x85C1827BF34DD7A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x85C1827BF34DD7A0`
/// - C++ signature: `void _0x85C1827BF34DD7A0(Any p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7)`
#[doc(alias = "_0x85C1827BF34DD7A0")]
#[doc(alias = "N_0x85C1827BF34DD7A0")]
#[inline]
pub fn _0x85c1827bf34dd7a0(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any) {
    invoke(0x85C1827BF34DD7A0, |args| {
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

/// `TASK::_0x85DB40816CF87C8E` — Native ID `0x85DB40816CF87C8E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x85DB40816CF87C8E`
/// - C++ signature: `void _0x85DB40816CF87C8E(Any p0)`
#[doc(alias = "_0x85DB40816CF87C8E")]
#[doc(alias = "N_0x85DB40816CF87C8E")]
#[inline]
pub fn _0x85db40816cf87c8e(p0: Any) {
    invoke(0x85DB40816CF87C8E, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x8BE4B2446849EF14` — Native ID `0x8BE4B2446849EF14` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8BE4B2446849EF14`
/// - C++ signature: `void _0x8BE4B2446849EF14(Entity p0, Entity p1, float p2, int p3, Entity p4, Entity p5, BOOL p6)`
#[doc(alias = "_0x8BE4B2446849EF14")]
#[doc(alias = "N_0x8BE4B2446849EF14")]
#[inline]
pub fn _0x8be4b2446849ef14(p0: Entity, p1: Entity, p2: f32, p3: i32, p4: Entity, p5: Entity, p6: bool) {
    invoke(0x8BE4B2446849EF14, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_0x8D23E81F25D0258C` — Native ID `0x8D23E81F25D0258C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8D23E81F25D0258C`
/// - C++ signature: `void _0x8D23E81F25D0258C(Entity p0, Entity p1, Entity p2, int p3, Hash p4, int p5, float p6, float p7)`
#[doc(alias = "_0x8D23E81F25D0258C")]
#[doc(alias = "N_0x8D23E81F25D0258C")]
#[inline]
pub fn _0x8d23e81f25d0258c(p0: Entity, p1: Entity, p2: Entity, p3: i32, p4: Hash, p5: i32, p6: f32, p7: f32) {
    invoke(0x8D23E81F25D0258C, |args| {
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

/// `TASK::_0x8D9A217ED906DA86` — Native ID `0x8D9A217ED906DA86` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8D9A217ED906DA86`
/// - C++ signature: `void _0x8D9A217ED906DA86(Entity p0)`
#[doc(alias = "_0x8D9A217ED906DA86")]
#[doc(alias = "N_0x8D9A217ED906DA86")]
#[inline]
pub fn _0x8d9a217ed906da86(p0: Entity) {
    invoke(0x8D9A217ED906DA86, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x8E62ADF720093A6E` — Native ID `0x8E62ADF720093A6E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8E62ADF720093A6E`
/// - C++ signature: `int _0x8E62ADF720093A6E(Entity p0, BOOL p1)`
#[doc(alias = "_0x8E62ADF720093A6E")]
#[doc(alias = "N_0x8E62ADF720093A6E")]
#[inline]
pub fn _0x8e62adf720093a6e(p0: Entity, p1: bool) -> i32 {
    invoke(0x8E62ADF720093A6E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x8F32D78F7BC2CA1D` — Native ID `0x8F32D78F7BC2CA1D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F32D78F7BC2CA1D`
/// - C++ signature: `void _0x8F32D78F7BC2CA1D(Entity p0, Entity p1, Vector3 p2, Any p3, Entity p4)`
#[doc(alias = "_0x8F32D78F7BC2CA1D")]
#[doc(alias = "N_0x8F32D78F7BC2CA1D")]
#[inline]
pub fn _0x8f32d78f7bc2ca1d(p0: Entity, p1: Entity, p2: Vector3, p3: Any, p4: Entity) {
    invoke(0x8F32D78F7BC2CA1D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_0x90A63DCA0338789C` — Native ID `0x90A63DCA0338789C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x90A63DCA0338789C`
/// - C++ signature: `void _0x90A63DCA0338789C()`
#[doc(alias = "_0x90A63DCA0338789C")]
#[doc(alias = "N_0x90A63DCA0338789C")]
#[inline]
pub fn _0x90a63dca0338789c() {
    invoke(0x90A63DCA0338789C, |_| {})
}

/// `TASK::_0x93987664031AED3F` — Native ID `0x93987664031AED3F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x93987664031AED3F`
/// - C++ signature: `void _0x93987664031AED3F(BOOL p0)`
#[doc(alias = "_0x93987664031AED3F")]
#[doc(alias = "N_0x93987664031AED3F")]
#[inline]
pub fn _0x93987664031aed3f(p0: bool) {
    invoke(0x93987664031AED3F, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0x95D7E0D259589299` — Native ID `0x95D7E0D259589299` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x95D7E0D259589299`
/// - C++ signature: `void _0x95D7E0D259589299(Entity p0, Hash p1)`
#[doc(alias = "_0x95D7E0D259589299")]
#[doc(alias = "N_0x95D7E0D259589299")]
#[inline]
pub fn _0x95d7e0d259589299(p0: Entity, p1: Hash) {
    invoke(0x95D7E0D259589299, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0x99E3B31A96BBCDB7` — Native ID `0x99E3B31A96BBCDB7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x99E3B31A96BBCDB7`
/// - C++ signature: `void _0x99E3B31A96BBCDB7(Vector3 p0, float p1, int p2)`
#[doc(alias = "_0x99E3B31A96BBCDB7")]
#[doc(alias = "N_0x99E3B31A96BBCDB7")]
#[inline]
pub fn _0x99e3b31a96bbcdb7(p0: Vector3, p1: f32, p2: i32) {
    invoke(0x99E3B31A96BBCDB7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0xA012FE5FF833DC7F` — Native ID `0xA012FE5FF833DC7F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA012FE5FF833DC7F`
/// - C++ signature: `void _0xA012FE5FF833DC7F(Entity p0, int p1, float p2)`
#[doc(alias = "_0xA012FE5FF833DC7F")]
#[doc(alias = "N_0xA012FE5FF833DC7F")]
#[inline]
pub fn _0xa012fe5ff833dc7f(p0: Entity, p1: i32, p2: f32) {
    invoke(0xA012FE5FF833DC7F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0xA0F0F71565FF603E` — Native ID `0xA0F0F71565FF603E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA0F0F71565FF603E`
/// - C++ signature: `void _0xA0F0F71565FF603E(int p0)`
#[doc(alias = "_0xA0F0F71565FF603E")]
#[doc(alias = "N_0xA0F0F71565FF603E")]
#[inline]
pub fn _0xa0f0f71565ff603e(p0: i32) {
    invoke(0xA0F0F71565FF603E, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xA15B990021F374EB` — Native ID `0xA15B990021F374EB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA15B990021F374EB`
/// - C++ signature: `void _0xA15B990021F374EB(Entity p0, float p1, float p2, float p3, float p4, float p5)`
#[doc(alias = "_0xA15B990021F374EB")]
#[doc(alias = "N_0xA15B990021F374EB")]
#[inline]
pub fn _0xa15b990021f374eb(p0: Entity, p1: f32, p2: f32, p3: f32, p4: f32, p5: f32) {
    invoke(0xA15B990021F374EB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_0xA190A50FF5C54423` — Native ID `0xA190A50FF5C54423` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA190A50FF5C54423`
/// - C++ signature: `BOOL _0xA190A50FF5C54423()`
#[doc(alias = "_0xA190A50FF5C54423")]
#[doc(alias = "N_0xA190A50FF5C54423")]
#[inline]
pub fn _0xa190a50ff5c54423() -> bool {
    invoke(0xA190A50FF5C54423, |_| {})
}

/// `TASK::_0xA1EA197B49682366` — Native ID `0xA1EA197B49682366` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA1EA197B49682366`
/// - C++ signature: `void _0xA1EA197B49682366(BOOL p0)`
#[doc(alias = "_0xA1EA197B49682366")]
#[doc(alias = "N_0xA1EA197B49682366")]
#[inline]
pub fn _0xa1ea197b49682366(p0: bool) {
    invoke(0xA1EA197B49682366, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xA270090D76B26A72` — Native ID `0xA270090D76B26A72` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA270090D76B26A72`
/// - C++ signature: `void _0xA270090D76B26A72(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xA270090D76B26A72")]
#[doc(alias = "N_0xA270090D76B26A72")]
#[inline]
pub fn _0xa270090d76b26a72(p0: Entity, p1: i32, p2: bool) {
    invoke(0xA270090D76B26A72, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0xA295A3E7493C5D63` — Native ID `0xA295A3E7493C5D63` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA295A3E7493C5D63`
/// - C++ signature: `void _0xA295A3E7493C5D63(Entity p0, Entity p1, float p2, int p3, int p4, float p5)`
#[doc(alias = "_0xA295A3E7493C5D63")]
#[doc(alias = "N_0xA295A3E7493C5D63")]
#[inline]
pub fn _0xa295a3e7493c5d63(p0: Entity, p1: Entity, p2: f32, p3: i32, p4: i32, p5: f32) {
    invoke(0xA295A3E7493C5D63, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_0xA3AE83F2BD1CAD11` — Native ID `0xA3AE83F2BD1CAD11` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA3AE83F2BD1CAD11`
/// - C++ signature: `void _0xA3AE83F2BD1CAD11(Entity p0)`
#[doc(alias = "_0xA3AE83F2BD1CAD11")]
#[doc(alias = "N_0xA3AE83F2BD1CAD11")]
#[inline]
pub fn _0xa3ae83f2bd1cad11(p0: Entity) {
    invoke(0xA3AE83F2BD1CAD11, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xA6DB2A5168DC59AD` — Native ID `0xA6DB2A5168DC59AD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA6DB2A5168DC59AD`
/// - C++ signature: `void _0xA6DB2A5168DC59AD(Entity p0, Entity p1, Vector3 p2, Hash p3)`
#[doc(alias = "_0xA6DB2A5168DC59AD")]
#[doc(alias = "N_0xA6DB2A5168DC59AD")]
#[inline]
pub fn _0xa6db2a5168dc59ad(p0: Entity, p1: Entity, p2: Vector3, p3: Hash) {
    invoke(0xA6DB2A5168DC59AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0xA7AB46F8C7289882` — Native ID `0xA7AB46F8C7289882` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA7AB46F8C7289882`
/// - C++ signature: `void _0xA7AB46F8C7289882(Entity p0, Entity p1, float p2, int p3, int p4, float p5, float p6, float p7, float p8, float p9, BOOL p10)`
#[doc(alias = "_0xA7AB46F8C7289882")]
#[doc(alias = "N_0xA7AB46F8C7289882")]
#[inline]
pub fn _0xa7ab46f8c7289882(p0: Entity, p1: Entity, p2: f32, p3: i32, p4: i32, p5: f32, p6: f32, p7: f32, p8: f32, p9: f32, p10: bool) {
    invoke(0xA7AB46F8C7289882, |args| {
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

/// `TASK::_0xA7C52ECA04D493C8` — Native ID `0xA7C52ECA04D493C8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA7C52ECA04D493C8`
/// - C++ signature: `void _0xA7C52ECA04D493C8(Entity p0, float p1)`
#[doc(alias = "_0xA7C52ECA04D493C8")]
#[doc(alias = "N_0xA7C52ECA04D493C8")]
#[inline]
pub fn _0xa7c52eca04d493c8(p0: Entity, p1: f32) {
    invoke(0xA7C52ECA04D493C8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xACD35AD2F75B0765` — Native ID `0xACD35AD2F75B0765` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xACD35AD2F75B0765`
/// - C++ signature: `void _0xACD35AD2F75B0765(BOOL p0)`
#[doc(alias = "_0xACD35AD2F75B0765")]
#[doc(alias = "N_0xACD35AD2F75B0765")]
#[inline]
pub fn _0xacd35ad2f75b0765(p0: bool) {
    invoke(0xACD35AD2F75B0765, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xAD1D7BF5EC838174` — Native ID `0xAD1D7BF5EC838174` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAD1D7BF5EC838174`
/// - C++ signature: `void _0xAD1D7BF5EC838174(BOOL p0)`
#[doc(alias = "_0xAD1D7BF5EC838174")]
#[doc(alias = "N_0xAD1D7BF5EC838174")]
#[inline]
pub fn _0xad1d7bf5ec838174(p0: bool) {
    invoke(0xAD1D7BF5EC838174, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xAD4B41008393E020` — Native ID `0xAD4B41008393E020` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAD4B41008393E020`
/// - C++ signature: `void _0xAD4B41008393E020(int p0)`
#[doc(alias = "_0xAD4B41008393E020")]
#[doc(alias = "N_0xAD4B41008393E020")]
#[inline]
pub fn _0xad4b41008393e020(p0: i32) {
    invoke(0xAD4B41008393E020, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xADC73992A7F4D4D9` — Native ID `0xADC73992A7F4D4D9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xADC73992A7F4D4D9`
/// - C++ signature: `BOOL _0xADC73992A7F4D4D9()`
#[doc(alias = "_0xADC73992A7F4D4D9")]
#[doc(alias = "N_0xADC73992A7F4D4D9")]
#[inline]
pub fn _0xadc73992a7f4d4d9() -> bool {
    invoke(0xADC73992A7F4D4D9, |_| {})
}

/// `TASK::_0xAF1BDB6B235E0019` — Native ID `0xAF1BDB6B235E0019` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAF1BDB6B235E0019`
/// - C++ signature: `BOOL _0xAF1BDB6B235E0019()`
#[doc(alias = "_0xAF1BDB6B235E0019")]
#[doc(alias = "N_0xAF1BDB6B235E0019")]
#[inline]
pub fn _0xaf1bdb6b235e0019() -> bool {
    invoke(0xAF1BDB6B235E0019, |_| {})
}

/// `TASK::_0xB3BF6B4F52778969` — Native ID `0xB3BF6B4F52778969` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB3BF6B4F52778969`
/// - C++ signature: `BOOL _0xB3BF6B4F52778969(Entity p0)`
#[doc(alias = "_0xB3BF6B4F52778969")]
#[doc(alias = "N_0xB3BF6B4F52778969")]
#[inline]
pub fn _0xb3bf6b4f52778969(p0: Entity) -> bool {
    invoke(0xB3BF6B4F52778969, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xB453528FA42C4386` — Native ID `0xB453528FA42C4386` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB453528FA42C4386`
/// - C++ signature: `void _0xB453528FA42C4386(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0xB453528FA42C4386")]
#[doc(alias = "N_0xB453528FA42C4386")]
#[inline]
pub fn _0xb453528fa42c4386(p0: Entity, p1: bool, p2: bool) {
    invoke(0xB453528FA42C4386, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0xB5664A396CABC709` — Native ID `0xB5664A396CABC709` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB5664A396CABC709`
/// - C++ signature: `BOOL _0xB5664A396CABC709(Entity p0, BOOL p1)`
#[doc(alias = "_0xB5664A396CABC709")]
#[doc(alias = "N_0xB5664A396CABC709")]
#[inline]
pub fn _0xb5664a396cabc709(p0: Entity, p1: bool) -> bool {
    invoke(0xB5664A396CABC709, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xB79C24D385DE0363` — Native ID `0xB79C24D385DE0363` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB79C24D385DE0363`
/// - C++ signature: `void _0xB79C24D385DE0363(Entity p0, int p1, Vector3 p2, float p3, Hash p4)`
#[doc(alias = "_0xB79C24D385DE0363")]
#[doc(alias = "N_0xB79C24D385DE0363")]
#[inline]
pub fn _0xb79c24d385de0363(p0: Entity, p1: i32, p2: Vector3, p3: f32, p4: Hash) {
    invoke(0xB79C24D385DE0363, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_0xB885A724498124A9` — Native ID `0xB885A724498124A9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB885A724498124A9`
/// - C++ signature: `void _0xB885A724498124A9(Entity p0, Entity p1, Vector3 p2, float p3, int p4, float p5, int p6)`
#[doc(alias = "_0xB885A724498124A9")]
#[doc(alias = "N_0xB885A724498124A9")]
#[inline]
pub fn _0xb885a724498124a9(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: i32, p5: f32, p6: i32) {
    invoke(0xB885A724498124A9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_0xBCAEA8542F700DA7` — Native ID `0xBCAEA8542F700DA7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBCAEA8542F700DA7`
/// - C++ signature: `void _0xBCAEA8542F700DA7(Entity p0, BOOL p1)`
#[doc(alias = "_0xBCAEA8542F700DA7")]
#[doc(alias = "N_0xBCAEA8542F700DA7")]
#[inline]
pub fn _0xbcaea8542f700da7(p0: Entity, p1: bool) {
    invoke(0xBCAEA8542F700DA7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xBCC93DCE29E0A883` — Native ID `0xBCC93DCE29E0A883` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBCC93DCE29E0A883`
/// - C++ signature: `BOOL _0xBCC93DCE29E0A883(Entity p0)`
#[doc(alias = "_0xBCC93DCE29E0A883")]
#[doc(alias = "N_0xBCC93DCE29E0A883")]
#[inline]
pub fn _0xbcc93dce29e0a883(p0: Entity) -> bool {
    invoke(0xBCC93DCE29E0A883, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xBE6D5ABED21E81D5` — Native ID `0xBE6D5ABED21E81D5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBE6D5ABED21E81D5`
/// - C++ signature: `Entity _0xBE6D5ABED21E81D5(Entity p0, BOOL p1)`
#[doc(alias = "_0xBE6D5ABED21E81D5")]
#[doc(alias = "N_0xBE6D5ABED21E81D5")]
#[inline]
pub fn _0xbe6d5abed21e81d5(p0: Entity, p1: bool) -> Entity {
    invoke(0xBE6D5ABED21E81D5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xBF5E0AC0FB7E20F1` — Native ID `0xBF5E0AC0FB7E20F1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF5E0AC0FB7E20F1`
/// - C++ signature: `BOOL _0xBF5E0AC0FB7E20F1(Entity p0)`
#[doc(alias = "_0xBF5E0AC0FB7E20F1")]
#[doc(alias = "N_0xBF5E0AC0FB7E20F1")]
#[inline]
pub fn _0xbf5e0ac0fb7e20f1(p0: Entity) -> bool {
    invoke(0xBF5E0AC0FB7E20F1, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xBFCFFA7EB291CB6F` — Native ID `0xBFCFFA7EB291CB6F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBFCFFA7EB291CB6F`
/// - C++ signature: `BOOL _0xBFCFFA7EB291CB6F()`
#[doc(alias = "_0xBFCFFA7EB291CB6F")]
#[doc(alias = "N_0xBFCFFA7EB291CB6F")]
#[inline]
pub fn _0xbfcffa7eb291cb6f() -> bool {
    invoke(0xBFCFFA7EB291CB6F, |_| {})
}

/// `TASK::_0xC16F576B054990AC` — Native ID `0xC16F576B054990AC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC16F576B054990AC`
/// - C++ signature: `void _0xC16F576B054990AC(Entity p0, Entity p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, Any p13, Any p14, Any p15, Any p16, Any p17, Entity p18, Any p19)`
#[doc(alias = "_0xC16F576B054990AC")]
#[doc(alias = "N_0xC16F576B054990AC")]
#[inline]
pub fn _0xc16f576b054990ac(p0: Entity, p1: Entity, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: Any, p14: Any, p15: Any, p16: Any, p17: Any, p18: Entity, p19: Any) {
    invoke(0xC16F576B054990AC, |args| {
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
    })
}

/// `TASK::_0xC2E08EC7A087E958` — Native ID `0xC2E08EC7A087E958` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC2E08EC7A087E958`
/// - C++ signature: `void _0xC2E08EC7A087E958(Entity p0, Vector3 p1)`
#[doc(alias = "_0xC2E08EC7A087E958")]
#[doc(alias = "N_0xC2E08EC7A087E958")]
#[inline]
pub fn _0xc2e08ec7a087e958(p0: Entity, p1: Vector3) {
    invoke(0xC2E08EC7A087E958, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xC4FFB93352332618` — Native ID `0xC4FFB93352332618` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC4FFB93352332618`
/// - C++ signature: `void _0xC4FFB93352332618(Entity p0, float p1)`
#[doc(alias = "_0xC4FFB93352332618")]
#[doc(alias = "N_0xC4FFB93352332618")]
#[inline]
pub fn _0xc4ffb93352332618(p0: Entity, p1: f32) {
    invoke(0xC4FFB93352332618, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xC554E190C71CC675` — Native ID `0xC554E190C71CC675` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC554E190C71CC675`
/// - C++ signature: `void _0xC554E190C71CC675(Entity p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, Any p13, Any p14, Any p15, Any p16, BOOL p17)`
#[doc(alias = "_0xC554E190C71CC675")]
#[doc(alias = "N_0xC554E190C71CC675")]
#[inline]
pub fn _0xc554e190c71cc675(p0: Entity, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: Any, p14: Any, p15: Any, p16: Any, p17: bool) {
    invoke(0xC554E190C71CC675, |args| {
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

/// `TASK::_0xC5915E096167EC72` — Native ID `0xC5915E096167EC72` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC5915E096167EC72`
/// - C++ signature: `void _0xC5915E096167EC72(Entity p0)`
#[doc(alias = "_0xC5915E096167EC72")]
#[doc(alias = "N_0xC5915E096167EC72")]
#[inline]
pub fn _0xc5915e096167ec72(p0: Entity) {
    invoke(0xC5915E096167EC72, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xC76D69C0D24A8814` — Native ID `0xC76D69C0D24A8814` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC76D69C0D24A8814`
/// - C++ signature: `int _0xC76D69C0D24A8814(int p0)`
#[doc(alias = "_0xC76D69C0D24A8814")]
#[doc(alias = "N_0xC76D69C0D24A8814")]
#[inline]
pub fn _0xc76d69c0d24a8814(p0: i32) -> i32 {
    invoke(0xC76D69C0D24A8814, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xC794B27456A4CCE0` — Native ID `0xC794B27456A4CCE0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC794B27456A4CCE0`
/// - C++ signature: `void _0xC794B27456A4CCE0(Entity p0, Entity p1, float p2, int p3, float p4, float p5)`
#[doc(alias = "_0xC794B27456A4CCE0")]
#[doc(alias = "N_0xC794B27456A4CCE0")]
#[inline]
pub fn _0xc794b27456a4cce0(p0: Entity, p1: Entity, p2: f32, p3: i32, p4: f32, p5: f32) {
    invoke(0xC794B27456A4CCE0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_0xC86FEA3B3089418C` — Native ID `0xC86FEA3B3089418C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC86FEA3B3089418C`
/// - C++ signature: `void _0xC86FEA3B3089418C(Entity p0, int p1)`
#[doc(alias = "_0xC86FEA3B3089418C")]
#[doc(alias = "N_0xC86FEA3B3089418C")]
#[inline]
pub fn _0xc86fea3b3089418c(p0: Entity, p1: i32) {
    invoke(0xC86FEA3B3089418C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xC8F712EF944356CC` — Native ID `0xC8F712EF944356CC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC8F712EF944356CC`
/// - C++ signature: `BOOL _0xC8F712EF944356CC(int p0, Vector3 p1, int p2)`
#[doc(alias = "_0xC8F712EF944356CC")]
#[doc(alias = "N_0xC8F712EF944356CC")]
#[inline]
pub fn _0xc8f712ef944356cc(p0: i32, p1: Vector3, p2: i32) -> bool {
    invoke(0xC8F712EF944356CC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0xCA3844AB49934A59` — Native ID `0xCA3844AB49934A59` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCA3844AB49934A59`
/// - C++ signature: `BOOL _0xCA3844AB49934A59(Entity p0, int p1, float p2, int p3)`
#[doc(alias = "_0xCA3844AB49934A59")]
#[doc(alias = "N_0xCA3844AB49934A59")]
#[inline]
pub fn _0xca3844ab49934a59(p0: Entity, p1: i32, p2: f32, p3: i32) -> bool {
    invoke(0xCA3844AB49934A59, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0xCAB5B4FC7CB24446` — Native ID `0xCAB5B4FC7CB24446` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCAB5B4FC7CB24446`
/// - C++ signature: `void _0xCAB5B4FC7CB24446(Entity p0, Entity p1, Vector3 p2, int p3, int p4)`
#[doc(alias = "_0xCAB5B4FC7CB24446")]
#[doc(alias = "N_0xCAB5B4FC7CB24446")]
#[inline]
pub fn _0xcab5b4fc7cb24446(p0: Entity, p1: Entity, p2: Vector3, p3: i32, p4: i32) {
    invoke(0xCAB5B4FC7CB24446, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_0xCC398F7355E68EE2` — Native ID `0xCC398F7355E68EE2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCC398F7355E68EE2`
/// - C++ signature: `void _0xCC398F7355E68EE2(Entity p0, Entity p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, Any p13, Any p14, Any p15, Any p16, Any p17, BOOL p18, float p19, float p20, float p21, float p22, float p23)`
#[doc(alias = "_0xCC398F7355E68EE2")]
#[doc(alias = "N_0xCC398F7355E68EE2")]
#[inline]
pub fn _0xcc398f7355e68ee2(p0: Entity, p1: Entity, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: Any, p14: Any, p15: Any, p16: Any, p17: Any, p18: bool, p19: f32, p20: f32, p21: f32, p22: f32, p23: f32) {
    invoke(0xCC398F7355E68EE2, |args| {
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
        push_arg(args, &p22);
        push_arg(args, &p23);
    })
}

/// `TASK::_0xCEEFB77101293046` — Native ID `0xCEEFB77101293046` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCEEFB77101293046`
/// - C++ signature: `BOOL _0xCEEFB77101293046(Entity p0, Any p1)`
#[doc(alias = "_0xCEEFB77101293046")]
#[doc(alias = "N_0xCEEFB77101293046")]
#[inline]
pub fn _0xceefb77101293046(p0: Entity, p1: Any) -> bool {
    invoke(0xCEEFB77101293046, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xD3F95347D3DD9734` — Native ID `0xD3F95347D3DD9734` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD3F95347D3DD9734`
/// - C++ signature: `BOOL _0xD3F95347D3DD9734(int p0)`
#[doc(alias = "_0xD3F95347D3DD9734")]
#[doc(alias = "N_0xD3F95347D3DD9734")]
#[inline]
pub fn _0xd3f95347d3dd9734(p0: i32) -> bool {
    invoke(0xD3F95347D3DD9734, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xD49F6A56CC71810A` — Native ID `0xD49F6A56CC71810A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD49F6A56CC71810A`
/// - C++ signature: `void _0xD49F6A56CC71810A(Entity p0, Entity p1, int p2, float p3, float p4, float p5, float p6, int p7)`
#[doc(alias = "_0xD49F6A56CC71810A")]
#[doc(alias = "N_0xD49F6A56CC71810A")]
#[inline]
pub fn _0xd49f6a56cc71810a(p0: Entity, p1: Entity, p2: i32, p3: f32, p4: f32, p5: f32, p6: f32, p7: i32) {
    invoke(0xD49F6A56CC71810A, |args| {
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

/// `TASK::_0xD55E176AFBCE32A7` — Native ID `0xD55E176AFBCE32A7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD55E176AFBCE32A7`
/// - C++ signature: `void _0xD55E176AFBCE32A7(Entity p0)`
#[doc(alias = "_0xD55E176AFBCE32A7")]
#[doc(alias = "N_0xD55E176AFBCE32A7")]
#[inline]
pub fn _0xd55e176afbce32a7(p0: Entity) {
    invoke(0xD55E176AFBCE32A7, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xD580563EA0D2737B` — Native ID `0xD580563EA0D2737B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD580563EA0D2737B`
/// - C++ signature: `void _0xD580563EA0D2737B(Entity p0, Entity p1, Entity p2, int p3)`
#[doc(alias = "_0xD580563EA0D2737B")]
#[doc(alias = "N_0xD580563EA0D2737B")]
#[inline]
pub fn _0xd580563ea0d2737b(p0: Entity, p1: Entity, p2: Entity, p3: i32) {
    invoke(0xD580563EA0D2737B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0xD62F05CC9AB7E9A5` — Native ID `0xD62F05CC9AB7E9A5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD62F05CC9AB7E9A5`
/// - C++ signature: `void _0xD62F05CC9AB7E9A5(Entity p0, float p1)`
#[doc(alias = "_0xD62F05CC9AB7E9A5")]
#[doc(alias = "N_0xD62F05CC9AB7E9A5")]
#[inline]
pub fn _0xd62f05cc9ab7e9a5(p0: Entity, p1: f32) {
    invoke(0xD62F05CC9AB7E9A5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xD6634C05C27530A1` — Native ID `0xD6634C05C27530A1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD6634C05C27530A1`
/// - C++ signature: `BOOL _0xD6634C05C27530A1()`
#[doc(alias = "_0xD6634C05C27530A1")]
#[doc(alias = "N_0xD6634C05C27530A1")]
#[inline]
pub fn _0xd6634c05c27530a1() -> bool {
    invoke(0xD6634C05C27530A1, |_| {})
}

/// `TASK::_0xD718021CFCC036E7` — Native ID `0xD718021CFCC036E7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD718021CFCC036E7`
/// - C++ signature: `void _0xD718021CFCC036E7(Any p0)`
#[doc(alias = "_0xD718021CFCC036E7")]
#[doc(alias = "N_0xD718021CFCC036E7")]
#[inline]
pub fn _0xd718021cfcc036e7(p0: Any) {
    invoke(0xD718021CFCC036E7, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xD74DEAB640ACE9DC` — Native ID `0xD74DEAB640ACE9DC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD74DEAB640ACE9DC`
/// - C++ signature: `Any _0xD74DEAB640ACE9DC(Entity p0)`
#[doc(alias = "_0xD74DEAB640ACE9DC")]
#[doc(alias = "N_0xD74DEAB640ACE9DC")]
#[inline]
pub fn _0xd74deab640ace9dc(p0: Entity) -> Any {
    invoke(0xD74DEAB640ACE9DC, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xD972C27B2C02FCC7` — Native ID `0xD972C27B2C02FCC7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD972C27B2C02FCC7`
/// - C++ signature: `BOOL _0xD972C27B2C02FCC7(Entity p0)`
#[doc(alias = "_0xD972C27B2C02FCC7")]
#[doc(alias = "N_0xD972C27B2C02FCC7")]
#[inline]
pub fn _0xd972c27b2c02fcc7(p0: Entity) -> bool {
    invoke(0xD972C27B2C02FCC7, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xDC0D9CA87A56EFA0` — Native ID `0xDC0D9CA87A56EFA0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDC0D9CA87A56EFA0`
/// - C++ signature: `void _0xDC0D9CA87A56EFA0(Entity p0, int p1, float p2, float p3, BOOL p4)`
#[doc(alias = "_0xDC0D9CA87A56EFA0")]
#[doc(alias = "N_0xDC0D9CA87A56EFA0")]
#[inline]
pub fn _0xdc0d9ca87a56efa0(p0: Entity, p1: i32, p2: f32, p3: f32, p4: bool) {
    invoke(0xDC0D9CA87A56EFA0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_0xE0B32438927A18FF` — Native ID `0xE0B32438927A18FF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE0B32438927A18FF`
/// - C++ signature: `void _0xE0B32438927A18FF(Entity p0)`
#[doc(alias = "_0xE0B32438927A18FF")]
#[doc(alias = "N_0xE0B32438927A18FF")]
#[inline]
pub fn _0xe0b32438927a18ff(p0: Entity) {
    invoke(0xE0B32438927A18FF, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xE2890029CD45BC3A` — Native ID `0xE2890029CD45BC3A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE2890029CD45BC3A`
/// - C++ signature: `void _0xE2890029CD45BC3A(Entity p0, Vector3 p1, float p2, float p3)`
#[doc(alias = "_0xE2890029CD45BC3A")]
#[doc(alias = "N_0xE2890029CD45BC3A")]
#[inline]
pub fn _0xe2890029cd45bc3a(p0: Entity, p1: Vector3, p2: f32, p3: f32) {
    invoke(0xE2890029CD45BC3A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0xE4F44DDCE5829C34` — Native ID `0xE4F44DDCE5829C34` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE4F44DDCE5829C34`
/// - C++ signature: `void _0xE4F44DDCE5829C34(Entity p0)`
#[doc(alias = "_0xE4F44DDCE5829C34")]
#[doc(alias = "N_0xE4F44DDCE5829C34")]
#[inline]
pub fn _0xe4f44ddce5829c34(p0: Entity) {
    invoke(0xE4F44DDCE5829C34, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xE66892DEEDA3D25F` — Native ID `0xE66892DEEDA3D25F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE66892DEEDA3D25F`
/// - C++ signature: `void _0xE66892DEEDA3D25F(Entity p0, Vector3 p1, int p2, Any p3, float p4, int p5, Entity p6)`
#[doc(alias = "_0xE66892DEEDA3D25F")]
#[doc(alias = "N_0xE66892DEEDA3D25F")]
#[inline]
pub fn _0xe66892deeda3d25f(p0: Entity, p1: Vector3, p2: i32, p3: Any, p4: f32, p5: i32, p6: Entity) {
    invoke(0xE66892DEEDA3D25F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_0xE7F6642277E42D09` — Native ID `0xE7F6642277E42D09` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE7F6642277E42D09`
/// - C++ signature: `void _0xE7F6642277E42D09(Entity p0, int p1)`
#[doc(alias = "_0xE7F6642277E42D09")]
#[doc(alias = "N_0xE7F6642277E42D09")]
#[inline]
pub fn _0xe7f6642277e42d09(p0: Entity, p1: i32) {
    invoke(0xE7F6642277E42D09, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xE94D8ED728CDA515` — Native ID `0xE94D8ED728CDA515` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE94D8ED728CDA515`
/// - C++ signature: `void _0xE94D8ED728CDA515(Entity p0, float p1)`
#[doc(alias = "_0xE94D8ED728CDA515")]
#[doc(alias = "N_0xE94D8ED728CDA515")]
#[inline]
pub fn _0xe94d8ed728cda515(p0: Entity, p1: f32) {
    invoke(0xE94D8ED728CDA515, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xE9ED1A8859FB5412` — Native ID `0xE9ED1A8859FB5412` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE9ED1A8859FB5412`
/// - C++ signature: `void _0xE9ED1A8859FB5412(Entity p0)`
#[doc(alias = "_0xE9ED1A8859FB5412")]
#[doc(alias = "N_0xE9ED1A8859FB5412")]
#[inline]
pub fn _0xe9ed1a8859fb5412(p0: Entity) {
    invoke(0xE9ED1A8859FB5412, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xEBD307C0D2ACD155` — Native ID `0xEBD307C0D2ACD155` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEBD307C0D2ACD155`
/// - C++ signature: `void _0xEBD307C0D2ACD155(Entity p0, Entity p1, Entity p2, BOOL p3, int p4, float p5, float p6, int p7)`
#[doc(alias = "_0xEBD307C0D2ACD155")]
#[doc(alias = "N_0xEBD307C0D2ACD155")]
#[inline]
pub fn _0xebd307c0d2acd155(p0: Entity, p1: Entity, p2: Entity, p3: bool, p4: i32, p5: f32, p6: f32, p7: i32) {
    invoke(0xEBD307C0D2ACD155, |args| {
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

/// `TASK::_0xEC879BE0CF4540DF` — Native ID `0xEC879BE0CF4540DF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEC879BE0CF4540DF`
/// - C++ signature: `void _0xEC879BE0CF4540DF(int p0, int p1, int p2)`
#[doc(alias = "_0xEC879BE0CF4540DF")]
#[doc(alias = "N_0xEC879BE0CF4540DF")]
#[inline]
pub fn _0xec879be0cf4540df(p0: i32, p1: i32, p2: i32) {
    invoke(0xEC879BE0CF4540DF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_0xEEA36FAE7FABEB0A` — Native ID `0xEEA36FAE7FABEB0A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEEA36FAE7FABEB0A`
/// - C++ signature: `void _0xEEA36FAE7FABEB0A(Entity p0, Entity p1, int p2, Any p3, float p4, int p5, Entity p6)`
#[doc(alias = "_0xEEA36FAE7FABEB0A")]
#[doc(alias = "N_0xEEA36FAE7FABEB0A")]
#[inline]
pub fn _0xeea36fae7fabeb0a(p0: Entity, p1: Entity, p2: i32, p3: Any, p4: f32, p5: i32, p6: Entity) {
    invoke(0xEEA36FAE7FABEB0A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_0xEF7C1021FB479A54` — Native ID `0xEF7C1021FB479A54` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF7C1021FB479A54`
/// - C++ signature: `void _0xEF7C1021FB479A54(Entity p0)`
#[doc(alias = "_0xEF7C1021FB479A54")]
#[doc(alias = "N_0xEF7C1021FB479A54")]
#[inline]
pub fn _0xef7c1021fb479a54(p0: Entity) {
    invoke(0xEF7C1021FB479A54, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_0xF0472BBAAAD07D6D` — Native ID `0xF0472BBAAAD07D6D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF0472BBAAAD07D6D`
/// - C++ signature: `BOOL _0xF0472BBAAAD07D6D(Entity p0, Any p1, int p2, BOOL p3)`
#[doc(alias = "_0xF0472BBAAAD07D6D")]
#[doc(alias = "N_0xF0472BBAAAD07D6D")]
#[inline]
pub fn _0xf0472bbaaad07d6d(p0: Entity, p1: Any, p2: i32, p3: bool) -> bool {
    invoke(0xF0472BBAAAD07D6D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_0xF121C1B254B9E9A0` — Native ID `0xF121C1B254B9E9A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF121C1B254B9E9A0`
/// - C++ signature: `void _0xF121C1B254B9E9A0(Entity p0, int p1)`
#[doc(alias = "_0xF121C1B254B9E9A0")]
#[doc(alias = "N_0xF121C1B254B9E9A0")]
#[inline]
pub fn _0xf121c1b254b9e9a0(p0: Entity, p1: i32) {
    invoke(0xF121C1B254B9E9A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xF3B516B4BECDC0B1` — Native ID `0xF3B516B4BECDC0B1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF3B516B4BECDC0B1`
/// - C++ signature: `void _0xF3B516B4BECDC0B1(Entity p0, Vector3 p1, int p2, int p3, BOOL p4)`
#[doc(alias = "_0xF3B516B4BECDC0B1")]
#[doc(alias = "N_0xF3B516B4BECDC0B1")]
#[inline]
pub fn _0xf3b516b4becdc0b1(p0: Entity, p1: Vector3, p2: i32, p3: i32, p4: bool) {
    invoke(0xF3B516B4BECDC0B1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_0xF59D5BEF7D6BF7CB` — Native ID `0xF59D5BEF7D6BF7CB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF59D5BEF7D6BF7CB`
/// - C++ signature: `void _0xF59D5BEF7D6BF7CB()`
#[doc(alias = "_0xF59D5BEF7D6BF7CB")]
#[doc(alias = "N_0xF59D5BEF7D6BF7CB")]
#[inline]
pub fn _0xf59d5bef7d6bf7cb() {
    invoke(0xF59D5BEF7D6BF7CB, |_| {})
}

/// `TASK::_0xF658A1A982B7210A` — Native ID `0xF658A1A982B7210A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF658A1A982B7210A`
/// - C++ signature: `void _0xF658A1A982B7210A(Entity p0, int p1)`
#[doc(alias = "_0xF658A1A982B7210A")]
#[doc(alias = "N_0xF658A1A982B7210A")]
#[inline]
pub fn _0xf658a1a982b7210a(p0: Entity, p1: i32) {
    invoke(0xF658A1A982B7210A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xF7643302E64BE4F1` — Native ID `0xF7643302E64BE4F1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF7643302E64BE4F1`
/// - C++ signature: `Entity _0xF7643302E64BE4F1(Entity p0, BOOL p1)`
#[doc(alias = "_0xF7643302E64BE4F1")]
#[doc(alias = "N_0xF7643302E64BE4F1")]
#[inline]
pub fn _0xf7643302e64be4f1(p0: Entity, p1: bool) -> Entity {
    invoke(0xF7643302E64BE4F1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_0xFC3DA909062674AE` — Native ID `0xFC3DA909062674AE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFC3DA909062674AE`
/// - C++ signature: `void _0xFC3DA909062674AE(Entity p0, Entity p1, Vector3 p2, float p3, int p4)`
#[doc(alias = "_0xFC3DA909062674AE")]
#[doc(alias = "N_0xFC3DA909062674AE")]
#[inline]
pub fn _0xfc3da909062674ae(p0: Entity, p1: Entity, p2: Vector3, p3: f32, p4: i32) {
    invoke(0xFC3DA909062674AE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_ADD_FLEE_TARGET_COORDS` — Native ID `0x312C8DA5170E5A4B` (`guide`).
///
/// - FiveM Lua alias: `_AddFleeTargetCoords`
/// - C++ signature: `void _ADD_FLEE_TARGET_COORDS(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "_ADD_FLEE_TARGET_COORDS")]
#[doc(alias = "_AddFleeTargetCoords")]
#[inline]
pub fn _add_flee_target_coords(p0: Entity, p1: Vector3, p2: f32) {
    invoke(0x312C8DA5170E5A4B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_CLEAR_VEHICLE_TASKS` — Native ID `0x7283AAD6EBE439B3` (`guide`).
///
/// - FiveM Lua alias: `_ClearVehicleTasks`
/// - C++ signature: `void _CLEAR_VEHICLE_TASKS(Entity p0)`
#[doc(alias = "_CLEAR_VEHICLE_TASKS")]
#[doc(alias = "_ClearVehicleTasks")]
#[inline]
pub fn _clear_vehicle_tasks(p0: Entity) {
    invoke(0x7283AAD6EBE439B3, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_CLEAR_VEHICLE_TASKS_SECONDARY` — Native ID `0xF5A0B2E8145DF7E1` (`guide`).
///
/// - FiveM Lua alias: `_ClearVehicleTasksSecondary`
/// - C++ signature: `void _CLEAR_VEHICLE_TASKS_SECONDARY(Entity p0)`
#[doc(alias = "_CLEAR_VEHICLE_TASKS_SECONDARY")]
#[doc(alias = "_ClearVehicleTasksSecondary")]
#[inline]
pub fn _clear_vehicle_tasks_secondary(p0: Entity) {
    invoke(0xF5A0B2E8145DF7E1, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_DELETE_SCENARIO_POINT` — Native ID `0xB0A5FD7C7E6B7201` (`guide`).
///
/// - FiveM Lua alias: `_DeleteScenarioPoint`
/// - C++ signature: `void _DELETE_SCENARIO_POINT(Any p0)`
#[doc(alias = "_DELETE_SCENARIO_POINT")]
#[doc(alias = "_DeleteScenarioPoint")]
#[inline]
pub fn _delete_scenario_point(p0: Any) {
    invoke(0xB0A5FD7C7E6B7201, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_DOES_SCENARIO_GROUP_EXIST_HASH` — Native ID `0xC965D763891674AD` (`guide`).
///
/// - FiveM Lua alias: `_DoesScenarioGroupExistHash`
/// - C++ signature: `BOOL _DOES_SCENARIO_GROUP_EXIST_HASH(Hash p0)`
#[doc(alias = "_DOES_SCENARIO_GROUP_EXIST_HASH")]
#[doc(alias = "_DoesScenarioGroupExistHash")]
#[inline]
pub fn _does_scenario_group_exist_hash(p0: Hash) -> bool {
    invoke(0xC965D763891674AD, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_GET_HOLD_TO_REEL_SETTING_ENABLED` — Native ID `0x705AD601A6AD205C` (`guide`).
///
/// - FiveM Lua alias: `_GetHoldToReelSettingEnabled`
/// - C++ signature: `int _GET_HOLD_TO_REEL_SETTING_ENABLED()`
#[doc(alias = "_GET_HOLD_TO_REEL_SETTING_ENABLED")]
#[doc(alias = "_GetHoldToReelSettingEnabled")]
#[inline]
pub fn _get_hold_to_reel_setting_enabled() -> i32 {
    invoke(0x705AD601A6AD205C, |_| {})
}

/// `TASK::_GET_ITEM_INTERACTION_ENTITY_FROM_PED` — Native ID `0x58EB2497FA5FEFF1` (`guide`).
///
/// - FiveM Lua alias: `_GetItemInteractionEntityFromPed`
/// - C++ signature: `Entity _GET_ITEM_INTERACTION_ENTITY_FROM_PED(Entity p0, Hash p1)`
#[doc(alias = "_GET_ITEM_INTERACTION_ENTITY_FROM_PED")]
#[doc(alias = "_GetItemInteractionEntityFromPed")]
#[inline]
pub fn _get_item_interaction_entity_from_ped(p0: Entity, p1: Hash) -> Entity {
    invoke(0x58EB2497FA5FEFF1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_GET_PED_USING_SCENARIO_POINT` — Native ID `0xAC964F1DA459A66A` (`guide`).
///
/// - FiveM Lua alias: `_GetPedUsingScenarioPoint`
/// - C++ signature: `Entity _GET_PED_USING_SCENARIO_POINT(Any p0, int p1)`
#[doc(alias = "_GET_PED_USING_SCENARIO_POINT")]
#[doc(alias = "_GetPedUsingScenarioPoint")]
#[inline]
pub fn _get_ped_using_scenario_point(p0: Any, p1: i32) -> Entity {
    invoke(0xAC964F1DA459A66A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_GET_SCENARIO_POINT_COORDS` — Native ID `0xDE9F8FD657BAD22C` (`guide`).
///
/// - FiveM Lua alias: `_GetScenarioPointCoords`
/// - C++ signature: `Vector3 _GET_SCENARIO_POINT_COORDS(Entity p0, BOOL p1)`
#[doc(alias = "_GET_SCENARIO_POINT_COORDS")]
#[doc(alias = "_GetScenarioPointCoords")]
#[inline]
pub fn _get_scenario_point_coords(p0: Entity, p1: bool) -> Vector3 {
    invoke(0xDE9F8FD657BAD22C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_GET_SCENARIO_POINT_ENTITY` — Native ID `0x1682C3978B98E9A1` (`guide`).
///
/// - FiveM Lua alias: `_GetScenarioPointEntity`
/// - C++ signature: `Entity _GET_SCENARIO_POINT_ENTITY(Entity p0)`
#[doc(alias = "_GET_SCENARIO_POINT_ENTITY")]
#[doc(alias = "_GetScenarioPointEntity")]
#[inline]
pub fn _get_scenario_point_entity(p0: Entity) -> Entity {
    invoke(0x1682C3978B98E9A1, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_GET_SCENARIO_POINT_HEADING` — Native ID `0xB4557A3C46C158E7` (`guide`).
///
/// - FiveM Lua alias: `_GetScenarioPointHeading`
/// - C++ signature: `float _GET_SCENARIO_POINT_HEADING(Entity p0, BOOL p1)`
#[doc(alias = "_GET_SCENARIO_POINT_HEADING")]
#[doc(alias = "_GetScenarioPointHeading")]
#[inline]
pub fn _get_scenario_point_heading(p0: Entity, p1: bool) -> f32 {
    invoke(0xB4557A3C46C158E7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_GET_SCENARIO_POINT_PED_IS_USING` — Native ID `0x90ADCA6520866CCA` (`guide`).
///
/// - FiveM Lua alias: `_GetScenarioPointPedIsUsing`
/// - C++ signature: `Entity _GET_SCENARIO_POINT_PED_IS_USING(Entity p0, BOOL p1)`
#[doc(alias = "_GET_SCENARIO_POINT_PED_IS_USING")]
#[doc(alias = "_GetScenarioPointPedIsUsing")]
#[inline]
pub fn _get_scenario_point_ped_is_using(p0: Entity, p1: bool) -> Entity {
    invoke(0x90ADCA6520866CCA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_GET_SCENARIO_POINT_TYPE` — Native ID `0x5197855056DBAF4A` (`guide`).
///
/// - FiveM Lua alias: `_GetScenarioPointType`
/// - C++ signature: `Hash _GET_SCENARIO_POINT_TYPE(Any p0, int p1)`
#[doc(alias = "_GET_SCENARIO_POINT_TYPE")]
#[doc(alias = "_GetScenarioPointType")]
#[inline]
pub fn _get_scenario_point_type(p0: Any, p1: i32) -> Hash {
    invoke(0x5197855056DBAF4A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_GET_SCENARIO_POINT_TYPE_PED_IS_USING` — Native ID `0xAA78625DD2FA8E44` (`guide`).
///
/// - FiveM Lua alias: `_GetScenarioPointTypePedIsUsing`
/// - C++ signature: `int _GET_SCENARIO_POINT_TYPE_PED_IS_USING(Entity p0)`
#[doc(alias = "_GET_SCENARIO_POINT_TYPE_PED_IS_USING")]
#[doc(alias = "_GetScenarioPointTypePedIsUsing")]
#[inline]
pub fn _get_scenario_point_type_ped_is_using(p0: Entity) -> i32 {
    invoke(0xAA78625DD2FA8E44, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_GET_SCRIPT_TASK_ACTION_TIME` — Native ID `0xDA0746BD58EF23A2` (`guide`).
///
/// - FiveM Lua alias: `_GetScriptTaskActionTime`
/// - C++ signature: `float _GET_SCRIPT_TASK_ACTION_TIME(Entity p0, Hash p1)`
#[doc(alias = "_GET_SCRIPT_TASK_ACTION_TIME")]
#[doc(alias = "_GetScriptTaskActionTime")]
#[inline]
pub fn _get_script_task_action_time(p0: Entity, p1: Hash) -> f32 {
    invoke(0xDA0746BD58EF23A2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_GET_TASK_COMBAT_READY_TO_SHOOT` — Native ID `0xE26C9985A159AA0F` (`guide`).
///
/// - FiveM Lua alias: `_GetTaskCombatReadyToShoot`
/// - C++ signature: `BOOL _GET_TASK_COMBAT_READY_TO_SHOOT(Entity p0)`
#[doc(alias = "_GET_TASK_COMBAT_READY_TO_SHOOT")]
#[doc(alias = "_GetTaskCombatReadyToShoot")]
#[inline]
pub fn _get_task_combat_ready_to_shoot(p0: Entity) -> bool {
    invoke(0xE26C9985A159AA0F, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_HAS_REQUESTED_CARRIABLE_CONFIG_LOADED` — Native ID `0x7B5833A6470AD5C0` (`guide`).
///
/// - FiveM Lua alias: `_HasRequestedCarriableConfigLoaded`
/// - C++ signature: `BOOL _HAS_REQUESTED_CARRIABLE_CONFIG_LOADED(Hash p0, Entity p1)`
#[doc(alias = "_HAS_REQUESTED_CARRIABLE_CONFIG_LOADED")]
#[doc(alias = "_HasRequestedCarriableConfigLoaded")]
#[inline]
pub fn _has_requested_carriable_config_loaded(p0: Hash, p1: Entity) -> bool {
    invoke(0x7B5833A6470AD5C0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_IS_PED_ARRESTING_ANY_PED` — Native ID `0x2AD242DA563387A9` (`guide`).
///
/// - FiveM Lua alias: `_IsPedArrestingAnyPed`
/// - C++ signature: `BOOL _IS_PED_ARRESTING_ANY_PED(Entity p0)`
#[doc(alias = "_IS_PED_ARRESTING_ANY_PED")]
#[doc(alias = "_IsPedArrestingAnyPed")]
#[inline]
pub fn _is_ped_arresting_any_ped(p0: Entity) -> bool {
    invoke(0x2AD242DA563387A9, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_IS_PED_LOOKING_AT_COORD` — Native ID `0x1C090F3BAF70AFAC` (`guide`).
///
/// - FiveM Lua alias: `_IsPedLookingAtCoord`
/// - C++ signature: `BOOL _IS_PED_LOOKING_AT_COORD(Entity p0, Vector3 p1, float p2)`
#[doc(alias = "_IS_PED_LOOKING_AT_COORD")]
#[doc(alias = "_IsPedLookingAtCoord")]
#[inline]
pub fn _is_ped_looking_at_coord(p0: Entity, p1: Vector3, p2: f32) -> bool {
    invoke(0x1C090F3BAF70AFAC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_IS_SCENARIO_POINT_ACTIVE` — Native ID `0xA9FF9AF6F33C92BE` (`guide`).
///
/// - FiveM Lua alias: `_IsScenarioPointActive`
/// - C++ signature: `BOOL _IS_SCENARIO_POINT_ACTIVE(Entity p0)`
#[doc(alias = "_IS_SCENARIO_POINT_ACTIVE")]
#[doc(alias = "_IsScenarioPointActive")]
#[inline]
pub fn _is_scenario_point_active(p0: Entity) -> bool {
    invoke(0xA9FF9AF6F33C92BE, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_IS_SCENARIO_POINT_FLAG_SET` — Native ID `0xD047F9AF7A963C72` (`guide`).
///
/// - FiveM Lua alias: `_IsScenarioPointFlagSet`
/// - C++ signature: `BOOL _IS_SCENARIO_POINT_FLAG_SET(Any p0, int p1, int p2)`
#[doc(alias = "_IS_SCENARIO_POINT_FLAG_SET")]
#[doc(alias = "_IsScenarioPointFlagSet")]
#[inline]
pub fn _is_scenario_point_flag_set(p0: Any, p1: i32, p2: i32) -> bool {
    invoke(0xD047F9AF7A963C72, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_PED_IS_IN_SCENARIO_BASE` — Native ID `0x7648196AFD1444C6` (`guide`).
///
/// - FiveM Lua alias: `_PedIsInScenarioBase`
/// - C++ signature: `BOOL _PED_IS_IN_SCENARIO_BASE(Entity p0)`
#[doc(alias = "_PED_IS_IN_SCENARIO_BASE")]
#[doc(alias = "_PedIsInScenarioBase")]
#[inline]
pub fn _ped_is_in_scenario_base(p0: Entity) -> bool {
    invoke(0x7648196AFD1444C6, |args| {
        push_arg(args, &p0);
    })
}

/// `TASK::_REQUEST_CARRIABLE_CONFIG` — Native ID `0xB91E61D3008BA4FC` (`guide`).
///
/// - FiveM Lua alias: `_RequestCarriableConfig`
/// - C++ signature: `void _REQUEST_CARRIABLE_CONFIG(Hash p0, Entity p1)`
#[doc(alias = "_REQUEST_CARRIABLE_CONFIG")]
#[doc(alias = "_RequestCarriableConfig")]
#[inline]
pub fn _request_carriable_config(p0: Hash, p1: Entity) {
    invoke(0xB91E61D3008BA4FC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_SET_FISHING_BAIT` — Native ID `0x9C1989D664F3805F` (`guide`).
///
/// - FiveM Lua alias: `_SetFishingBait`
/// - C++ signature: `BOOL _SET_FISHING_BAIT(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_SET_FISHING_BAIT")]
#[doc(alias = "_SetFishingBait")]
#[inline]
pub fn _set_fishing_bait(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0x9C1989D664F3805F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_SET_ITEM_INTERACTION_STATE` — Native ID `0xCAC66A344CAC8F2A` (`guide`).
///
/// - FiveM Lua alias: `_SetItemInteractionState`
/// - C++ signature: `void _SET_ITEM_INTERACTION_STATE(Entity p0, Hash p1, float p2)`
#[doc(alias = "_SET_ITEM_INTERACTION_STATE")]
#[doc(alias = "_SetItemInteractionState")]
#[inline]
pub fn _set_item_interaction_state(p0: Entity, p1: Hash, p2: f32) {
    invoke(0xCAC66A344CAC8F2A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_SET_SCENARIO_GROUP_ENABLED_HASH` — Native ID `0x9154773266DA1224` (`guide`).
///
/// - FiveM Lua alias: `_SetScenarioGroupEnabledHash`
/// - C++ signature: `void _SET_SCENARIO_GROUP_ENABLED_HASH(Hash p0, BOOL p1)`
#[doc(alias = "_SET_SCENARIO_GROUP_ENABLED_HASH")]
#[doc(alias = "_SetScenarioGroupEnabledHash")]
#[inline]
pub fn _set_scenario_group_enabled_hash(p0: Hash, p1: bool) {
    invoke(0x9154773266DA1224, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_SET_SCENARIO_POINT_ACTIVE` — Native ID `0xFB06C111111B7D6C` (`guide`).
///
/// - FiveM Lua alias: `_SetScenarioPointActive`
/// - C++ signature: `void _SET_SCENARIO_POINT_ACTIVE(Entity p0, BOOL p1)`
#[doc(alias = "_SET_SCENARIO_POINT_ACTIVE")]
#[doc(alias = "_SetScenarioPointActive")]
#[inline]
pub fn _set_scenario_point_active(p0: Entity, p1: bool) {
    invoke(0xFB06C111111B7D6C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_SET_SCENARIO_POINT_FLAG` — Native ID `0x3DEEA2CBA50E6493` (`guide`).
///
/// - FiveM Lua alias: `_SetScenarioPointFlag`
/// - C++ signature: `void _SET_SCENARIO_POINT_FLAG(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_SET_SCENARIO_POINT_FLAG")]
#[doc(alias = "_SetScenarioPointFlag")]
#[inline]
pub fn _set_scenario_point_flag(p0: Entity, p1: i32, p2: bool) {
    invoke(0x3DEEA2CBA50E6493, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_TASK_BOARD_VEHICLE` — Native ID `0x7C8340831AC2E852` (`guide`).
///
/// - FiveM Lua alias: `_TaskBoardVehicle`
/// - C++ signature: `void _TASK_BOARD_VEHICLE(Entity p0, Entity p1, int p2, int p3, float p4, int p5)`
#[doc(alias = "_TASK_BOARD_VEHICLE")]
#[doc(alias = "_TaskBoardVehicle")]
#[inline]
pub fn _task_board_vehicle(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: f32, p5: i32) {
    invoke(0x7C8340831AC2E852, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_TASK_DISEMBARK_VEHICLE` — Native ID `0x4A5BE6D558397AB4` (`guide`).
///
/// - FiveM Lua alias: `_TaskDisembarkVehicle`
/// - C++ signature: `void _TASK_DISEMBARK_VEHICLE(Entity p0, Entity p1, int p2, int p3, float p4, int p5)`
#[doc(alias = "_TASK_DISEMBARK_VEHICLE")]
#[doc(alias = "_TaskDisembarkVehicle")]
#[inline]
pub fn _task_disembark_vehicle(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: f32, p5: i32) {
    invoke(0x4A5BE6D558397AB4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_TASK_FORCE_FIRE_AT_ENTITY_WHILE_AIMING` — Native ID `0xCE08AD99DBE913D0` (`guide`).
///
/// - FiveM Lua alias: `_TaskForceFireAtEntityWhileAiming`
/// - C++ signature: `void _TASK_FORCE_FIRE_AT_ENTITY_WHILE_AIMING(Entity p0, Entity p1, int p2, int p3, BOOL p4)`
#[doc(alias = "_TASK_FORCE_FIRE_AT_ENTITY_WHILE_AIMING")]
#[doc(alias = "_TaskForceFireAtEntityWhileAiming")]
#[inline]
pub fn _task_force_fire_at_entity_while_aiming(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: bool) {
    invoke(0xCE08AD99DBE913D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `TASK::_TASK_GUARD_DEFENSIVE_AREA` — Native ID `0x89453293E0364CC6` (`guide`).
///
/// - FiveM Lua alias: `_TaskGuardDefensiveArea`
/// - C++ signature: `void _TASK_GUARD_DEFENSIVE_AREA(Entity p0, int p1, Entity p2, float p3, float p4, int p5)`
#[doc(alias = "_TASK_GUARD_DEFENSIVE_AREA")]
#[doc(alias = "_TaskGuardDefensiveArea")]
#[inline]
pub fn _task_guard_defensive_area(p0: Entity, p1: i32, p2: Entity, p3: f32, p4: f32, p5: i32) {
    invoke(0x89453293E0364CC6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `TASK::_TASK_INTIMIDATED_2` — Native ID `0xE88E5D776CC533E5` (`guide`).
///
/// - FiveM Lua alias: `_TaskIntimidated2`
/// - C++ signature: `BOOL _TASK_INTIMIDATED_2(Entity p0, Entity p1, int p2, BOOL p3, BOOL p4, BOOL p5, BOOL p6, BOOL p7)`
#[doc(alias = "_TASK_INTIMIDATED_2")]
#[doc(alias = "_TaskIntimidated2")]
#[inline]
pub fn _task_intimidated_2(p0: Entity, p1: Entity, p2: i32, p3: bool, p4: bool, p5: bool, p6: bool, p7: bool) -> bool {
    invoke(0xE88E5D776CC533E5, |args| {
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

/// `TASK::_TASK_JUMP_2` — Native ID `0xEC828DAB6EF7CEFC` (`guide`).
///
/// - FiveM Lua alias: `_TaskJump2`
/// - C++ signature: `void _TASK_JUMP_2(Entity p0, Vector3 p1, Entity p2)`
#[doc(alias = "_TASK_JUMP_2")]
#[doc(alias = "_TaskJump2")]
#[inline]
pub fn _task_jump_2(p0: Entity, p1: Vector3, p2: Entity) {
    invoke(0xEC828DAB6EF7CEFC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `TASK::_TASK_KNOCKED_OUT_SET_DURATION` — Native ID `0x1E908484004ADF5C` (`guide`).
///
/// - FiveM Lua alias: `_TaskKnockedOutSetDuration`
/// - C++ signature: `void _TASK_KNOCKED_OUT_SET_DURATION(Entity p0, int p1)`
#[doc(alias = "_TASK_KNOCKED_OUT_SET_DURATION")]
#[doc(alias = "_TaskKnockedOutSetDuration")]
#[inline]
pub fn _task_knocked_out_set_duration(p0: Entity, p1: i32) {
    invoke(0x1E908484004ADF5C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_TASK_KNOCKED_OUT_SET_TUNING` — Native ID `0x3CE6C12574E0209C` (`guide`).
///
/// - FiveM Lua alias: `_TaskKnockedOutSetTuning`
/// - C++ signature: `void _TASK_KNOCKED_OUT_SET_TUNING(Entity p0, float p1)`
#[doc(alias = "_TASK_KNOCKED_OUT_SET_TUNING")]
#[doc(alias = "_TaskKnockedOutSetTuning")]
#[inline]
pub fn _task_knocked_out_set_tuning(p0: Entity, p1: f32) {
    invoke(0x3CE6C12574E0209C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_TASK_PERFORM_SEQUENCE_2` — Native ID `0x6291CF62B03F5079` (`guide`).
///
/// - FiveM Lua alias: `_TaskPerformSequence2`
/// - C++ signature: `void _TASK_PERFORM_SEQUENCE_2(Entity p0, int p1, float p2, float p3)`
#[doc(alias = "_TASK_PERFORM_SEQUENCE_2")]
#[doc(alias = "_TaskPerformSequence2")]
#[inline]
pub fn _task_perform_sequence_2(p0: Entity, p1: i32, p2: f32, p3: f32) {
    invoke(0x6291CF62B03F5079, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `TASK::_TASK_PUT_PED_DIRECTLY_INTO_COVER_FROM_COORDS` — Native ID `0x460656842075A7AA` (`guide`).
///
/// - FiveM Lua alias: `_TaskPutPedDirectlyIntoCoverFromCoords`
/// - C++ signature: `void _TASK_PUT_PED_DIRECTLY_INTO_COVER_FROM_COORDS(Entity p0, Entity p1, Entity p2, Vector3 p3, Vector3 p4, int p5, BOOL p6, Any p7, BOOL p8, BOOL p9, int p10, BOOL p11, BOOL p12, BOOL p13)`
#[doc(alias = "_TASK_PUT_PED_DIRECTLY_INTO_COVER_FROM_COORDS")]
#[doc(alias = "_TaskPutPedDirectlyIntoCoverFromCoords")]
#[inline]
pub fn _task_put_ped_directly_into_cover_from_coords(p0: Entity, p1: Entity, p2: Entity, p3: Vector3, p4: Vector3, p5: i32, p6: bool, p7: Any, p8: bool, p9: bool, p10: i32, p11: bool, p12: bool, p13: bool) {
    invoke(0x460656842075A7AA, |args| {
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

/// `TASK::_TASK_START_SCENARIO_IN_PLACE_2` — Native ID `0xD3102DEA56E81C60` (`guide`).
///
/// - FiveM Lua alias: `_TaskStartScenarioInPlace2`
/// - C++ signature: `void _TASK_START_SCENARIO_IN_PLACE_2(Entity p0, Entity p1, Any p2, int p3, BOOL p4, float p5, BOOL p6)`
#[doc(alias = "_TASK_START_SCENARIO_IN_PLACE_2")]
#[doc(alias = "_TaskStartScenarioInPlace2")]
#[inline]
pub fn _task_start_scenario_in_place_2(p0: Entity, p1: Entity, p2: Any, p3: i32, p4: bool, p5: f32, p6: bool) {
    invoke(0xD3102DEA56E81C60, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_TASK_VEHICLE_ADD_NEXT_DESTINATION` — Native ID `0x143AE814E2EDA7EB` (`guide`).
///
/// - FiveM Lua alias: `_TaskVehicleAddNextDestination`
/// - C++ signature: `void _TASK_VEHICLE_ADD_NEXT_DESTINATION(Entity p0, Vector3 p1)`
#[doc(alias = "_TASK_VEHICLE_ADD_NEXT_DESTINATION")]
#[doc(alias = "_TaskVehicleAddNextDestination")]
#[inline]
pub fn _task_vehicle_add_next_destination(p0: Entity, p1: Vector3) {
    invoke(0x143AE814E2EDA7EB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TASK::_TASK_VEHICLE_DRIVE_TO_COORD_2` — Native ID `0x04EFA25D0FEF70FE` (`guide`).
///
/// - FiveM Lua alias: `_TaskVehicleDriveToCoord2`
/// - C++ signature: `void _TASK_VEHICLE_DRIVE_TO_COORD_2(Entity p0, Vector3 p1, float p2, int p3, int p4, float p5, float p6)`
#[doc(alias = "_TASK_VEHICLE_DRIVE_TO_COORD_2")]
#[doc(alias = "_TaskVehicleDriveToCoord2")]
#[inline]
pub fn _task_vehicle_drive_to_coord_2(p0: Entity, p1: Vector3, p2: f32, p3: i32, p4: i32, p5: f32, p6: f32) {
    invoke(0x04EFA25D0FEF70FE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_TASK_VEHICLE_DRIVE_TO_DESTINATION_2` — Native ID `0x2C331D45C6EF8C46` (`guide`).
///
/// - FiveM Lua alias: `_TaskVehicleDriveToDestination2`
/// - C++ signature: `void _TASK_VEHICLE_DRIVE_TO_DESTINATION_2(Entity p0, Vector3 p1, float p2, Hash p3, int p4, float p5, float p6)`
#[doc(alias = "_TASK_VEHICLE_DRIVE_TO_DESTINATION_2")]
#[doc(alias = "_TaskVehicleDriveToDestination2")]
#[inline]
pub fn _task_vehicle_drive_to_destination_2(p0: Entity, p1: Vector3, p2: f32, p3: Hash, p4: i32, p5: f32, p6: f32) {
    invoke(0x2C331D45C6EF8C46, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `TASK::_TASK_VEHICLE_DRIVE_TO_POINT_2` — Native ID `0xE17418369ADB5767` (`guide`).
///
/// - FiveM Lua alias: `_TaskVehicleDriveToPoint2`
/// - C++ signature: `void _TASK_VEHICLE_DRIVE_TO_POINT_2(Entity p0, Vector3 p1, float p2, float p3, Hash p4)`
#[doc(alias = "_TASK_VEHICLE_DRIVE_TO_POINT_2")]
#[doc(alias = "_TaskVehicleDriveToPoint2")]
#[inline]
pub fn _task_vehicle_drive_to_point_2(p0: Entity, p1: Vector3, p2: f32, p3: f32, p4: Hash) {
    invoke(0xE17418369ADB5767, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}
