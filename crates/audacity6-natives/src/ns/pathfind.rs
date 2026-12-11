//! GTA VI `PATHFIND` native functions (70 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `PATHFIND::ADD_NAVMESH_BLOCKING_OBJECT` — Native ID `0x91AFD0A5032A371F` (`corroborated`).
///
/// - FiveM Lua alias: `AddNavmeshBlockingObject`
/// - C++ signature: `int ADD_NAVMESH_BLOCKING_OBJECT(Vector3 p0, Vector3 p1, float p2, BOOL p3, int p4)`
#[doc(alias = "ADD_NAVMESH_BLOCKING_OBJECT")]
#[doc(alias = "AddNavmeshBlockingObject")]
#[inline]
pub fn add_navmesh_blocking_object(p0: Vector3, p1: Vector3, p2: f32, p3: bool, p4: i32) -> i32 {
    invoke(0x91AFD0A5032A371F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PATHFIND::ADD_NAVMESH_REQUIRED_REGION` — Native ID `0x3C5403F730DEC5A0` (`inferred-high`).
///
/// - FiveM Lua alias: `AddNavmeshRequiredRegion`
/// - C++ signature: `void ADD_NAVMESH_REQUIRED_REGION(float p0, float p1, float p2)`
#[doc(alias = "ADD_NAVMESH_REQUIRED_REGION")]
#[doc(alias = "AddNavmeshRequiredRegion")]
#[inline]
pub fn add_navmesh_required_region(p0: f32, p1: f32, p2: f32) {
    invoke(0x3C5403F730DEC5A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PATHFIND::ARE_ALL_NAVMESH_REGIONS_LOADED` — Native ID `0xE6B5C5157BEA26A4` (`corroborated`).
///
/// - FiveM Lua alias: `AreAllNavmeshRegionsLoaded`
/// - C++ signature: `BOOL ARE_ALL_NAVMESH_REGIONS_LOADED()`
#[doc(alias = "ARE_ALL_NAVMESH_REGIONS_LOADED")]
#[doc(alias = "AreAllNavmeshRegionsLoaded")]
#[inline]
pub fn are_all_navmesh_regions_loaded() -> bool {
    invoke(0xE6B5C5157BEA26A4, |_| {})
}

/// `PATHFIND::DOES_NAVMESH_BLOCKING_OBJECT_EXIST` — Native ID `0xB4ECDC66F1514F24` (`corroborated`).
///
/// - FiveM Lua alias: `DoesNavmeshBlockingObjectExist`
/// - C++ signature: `BOOL DOES_NAVMESH_BLOCKING_OBJECT_EXIST(int p0)`
#[doc(alias = "DOES_NAVMESH_BLOCKING_OBJECT_EXIST")]
#[doc(alias = "DoesNavmeshBlockingObjectExist")]
#[inline]
pub fn does_navmesh_blocking_object_exist(p0: i32) -> bool {
    invoke(0xB4ECDC66F1514F24, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::GET_APPROX_FLOOR_FOR_POINT` — Native ID `0xB0D1AE7ACC9AEE5C` (`corroborated`).
///
/// - FiveM Lua alias: `GetApproxFloorForPoint`
/// - C++ signature: `float GET_APPROX_FLOOR_FOR_POINT(float p0, float p1)`
#[doc(alias = "GET_APPROX_FLOOR_FOR_POINT")]
#[doc(alias = "GetApproxFloorForPoint")]
#[inline]
pub fn get_approx_floor_for_point(p0: f32, p1: f32) -> f32 {
    invoke(0xB0D1AE7ACC9AEE5C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::GET_APPROX_HEIGHT_FOR_POINT` — Native ID `0x12754704D63DB404` (`corroborated`).
///
/// - FiveM Lua alias: `GetApproxHeightForPoint`
/// - C++ signature: `float GET_APPROX_HEIGHT_FOR_POINT(float p0, float p1)`
#[doc(alias = "GET_APPROX_HEIGHT_FOR_POINT")]
#[doc(alias = "GetApproxHeightForPoint")]
#[inline]
pub fn get_approx_height_for_point(p0: f32, p1: f32) -> f32 {
    invoke(0x12754704D63DB404, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::GET_CLOSEST_ROAD` — Native ID `0x5A8F016DECD0AD44` (`corroborated`).
///
/// - FiveM Lua alias: `GetClosestRoad`
/// - C++ signature: `BOOL GET_CLOSEST_ROAD(Vector3 p0, float p1, BOOL p2, Any p3, Any p4, Any p5, Entity p6, BOOL p7)`
#[doc(alias = "GET_CLOSEST_ROAD")]
#[doc(alias = "GetClosestRoad")]
#[inline]
pub fn get_closest_road(p0: Vector3, p1: f32, p2: bool, p3: Any, p4: Any, p5: Any, p6: Entity, p7: bool) -> bool {
    invoke(0x5A8F016DECD0AD44, |args| {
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

/// `PATHFIND::GET_CLOSEST_VEHICLE_NODE_WITH_HEADING` — Native ID `0x34DBCCABDC3002B3` (`corroborated`).
///
/// - FiveM Lua alias: `GetClosestVehicleNodeWithHeading`
/// - C++ signature: `BOOL GET_CLOSEST_VEHICLE_NODE_WITH_HEADING(Vector3 p0, Any p1, Any p2, int p3, float p4, BOOL p5)`
#[doc(alias = "GET_CLOSEST_VEHICLE_NODE_WITH_HEADING")]
#[doc(alias = "GetClosestVehicleNodeWithHeading")]
#[inline]
pub fn get_closest_vehicle_node_with_heading(p0: Vector3, p1: Any, p2: Any, p3: i32, p4: f32, p5: bool) -> bool {
    invoke(0x34DBCCABDC3002B3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PATHFIND::GET_GPS_BLIP_ROUTE_FOUND` — Native ID `0x41605FF979625534` (`corroborated`).
///
/// - FiveM Lua alias: `GetGpsBlipRouteFound`
/// - C++ signature: `BOOL GET_GPS_BLIP_ROUTE_FOUND()`
#[doc(alias = "GET_GPS_BLIP_ROUTE_FOUND")]
#[doc(alias = "GetGpsBlipRouteFound")]
#[inline]
pub fn get_gps_blip_route_found() -> bool {
    invoke(0x41605FF979625534, |_| {})
}

/// `PATHFIND::GET_GPS_BLIP_ROUTE_LENGTH` — Native ID `0x0A37557A444BA3C3` (`corroborated`).
///
/// - FiveM Lua alias: `GetGpsBlipRouteLength`
/// - C++ signature: `int GET_GPS_BLIP_ROUTE_LENGTH()`
#[doc(alias = "GET_GPS_BLIP_ROUTE_LENGTH")]
#[doc(alias = "GetGpsBlipRouteLength")]
#[inline]
pub fn get_gps_blip_route_length() -> i32 {
    invoke(0x0A37557A444BA3C3, |_| {})
}

/// `PATHFIND::GET_NTH_CLOSEST_VEHICLE_NODE_FAVOUR_DIRECTION` — Native ID `0x9F9D0EB5D053DCA5` (`corroborated`).
///
/// - FiveM Lua alias: `GetNthClosestVehicleNodeFavourDirection`
/// - C++ signature: `BOOL GET_NTH_CLOSEST_VEHICLE_NODE_FAVOUR_DIRECTION(Vector3 p0, Vector3 p1, int p2, int p3, Entity p4, int p5)`
#[doc(alias = "GET_NTH_CLOSEST_VEHICLE_NODE_FAVOUR_DIRECTION")]
#[doc(alias = "GetNthClosestVehicleNodeFavourDirection")]
#[inline]
pub fn get_nth_closest_vehicle_node_favour_direction(p0: Vector3, p1: Vector3, p2: i32, p3: i32, p4: Entity, p5: i32) -> bool {
    invoke(0x9F9D0EB5D053DCA5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `PATHFIND::GET_NTH_CLOSEST_VEHICLE_NODE_ID_WITH_HEADING` — Native ID `0x58088992BEEB1557` (`corroborated`).
///
/// - FiveM Lua alias: `GetNthClosestVehicleNodeIdWithHeading`
/// - C++ signature: `int GET_NTH_CLOSEST_VEHICLE_NODE_ID_WITH_HEADING(Vector3 p0, int p1, Any p2, Any p3, int p4, float p5, BOOL p6)`
#[doc(alias = "GET_NTH_CLOSEST_VEHICLE_NODE_ID_WITH_HEADING")]
#[doc(alias = "GetNthClosestVehicleNodeIdWithHeading")]
#[inline]
pub fn get_nth_closest_vehicle_node_id_with_heading(p0: Vector3, p1: i32, p2: Any, p3: Any, p4: i32, p5: f32, p6: bool) -> i32 {
    invoke(0x58088992BEEB1557, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `PATHFIND::GET_POSITION_BY_SIDE_OF_ROAD` — Native ID `0x737FF61BE90B904E` (`corroborated`).
///
/// - FiveM Lua alias: `GetPositionBySideOfRoad`
/// - C++ signature: `BOOL GET_POSITION_BY_SIDE_OF_ROAD(Vector3 p0, int p1, Any p2)`
#[doc(alias = "GET_POSITION_BY_SIDE_OF_ROAD")]
#[doc(alias = "GetPositionBySideOfRoad")]
#[inline]
pub fn get_position_by_side_of_road(p0: Vector3, p1: i32, p2: Any) -> bool {
    invoke(0x737FF61BE90B904E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PATHFIND::GET_RANDOM_VEHICLE_NODE` — Native ID `0xBF48C5826C1F247B` (`corroborated`).
///
/// - FiveM Lua alias: `GetRandomVehicleNode`
/// - C++ signature: `BOOL GET_RANDOM_VEHICLE_NODE(Vector3 p0, float p1, BOOL p2, BOOL p3, BOOL p4, Any p5, Any p6)`
#[doc(alias = "GET_RANDOM_VEHICLE_NODE")]
#[doc(alias = "GetRandomVehicleNode")]
#[inline]
pub fn get_random_vehicle_node(p0: Vector3, p1: f32, p2: bool, p3: bool, p4: bool, p5: Any, p6: Any) -> bool {
    invoke(0xBF48C5826C1F247B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `PATHFIND::GET_SAFE_COORD_FOR_PED` — Native ID `0x75BE663549E37178` (`corroborated`).
///
/// - FiveM Lua alias: `GetSafeCoordForPed`
/// - C++ signature: `BOOL GET_SAFE_COORD_FOR_PED(Vector3 p0, BOOL p1, Any p2, int p3)`
#[doc(alias = "GET_SAFE_COORD_FOR_PED")]
#[doc(alias = "GetSafeCoordForPed")]
#[inline]
pub fn get_safe_coord_for_ped(p0: Vector3, p1: bool, p2: Any, p3: i32) -> bool {
    invoke(0x75BE663549E37178, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PATHFIND::GET_STREET_NAME_AT_COORD` — Native ID `0x4B3E1B3FD14BEF8D` (`corroborated`).
///
/// - FiveM Lua alias: `GetStreetNameAtCoord`
/// - C++ signature: `void GET_STREET_NAME_AT_COORD(Vector3 p0, Any p1, Any p2)`
#[doc(alias = "GET_STREET_NAME_AT_COORD")]
#[doc(alias = "GetStreetNameAtCoord")]
#[inline]
pub fn get_street_name_at_coord(p0: Vector3, p1: Any, p2: Any) {
    invoke(0x4B3E1B3FD14BEF8D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PATHFIND::GET_VEHICLE_NODE_IS_GPS_ALLOWED` — Native ID `0xB3A68B1C60FDF6F6` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleNodeIsGpsAllowed`
/// - C++ signature: `BOOL GET_VEHICLE_NODE_IS_GPS_ALLOWED(int p0)`
#[doc(alias = "GET_VEHICLE_NODE_IS_GPS_ALLOWED")]
#[doc(alias = "GetVehicleNodeIsGpsAllowed")]
#[inline]
pub fn get_vehicle_node_is_gps_allowed(p0: i32) -> bool {
    invoke(0xB3A68B1C60FDF6F6, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::GET_VEHICLE_NODE_IS_SWITCHED_OFF` — Native ID `0x2083D368D7ACC242` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleNodeIsSwitchedOff`
/// - C++ signature: `int GET_VEHICLE_NODE_IS_SWITCHED_OFF(int p0)`
#[doc(alias = "GET_VEHICLE_NODE_IS_SWITCHED_OFF")]
#[doc(alias = "GetVehicleNodeIsSwitchedOff")]
#[inline]
pub fn get_vehicle_node_is_switched_off(p0: i32) -> i32 {
    invoke(0x2083D368D7ACC242, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::GET_VEHICLE_NODE_POSITION` — Native ID `0xDB211E0471728D00` (`corroborated`).
///
/// - FiveM Lua alias: `GetVehicleNodePosition`
/// - C++ signature: `void GET_VEHICLE_NODE_POSITION(int p0, Any p1)`
#[doc(alias = "GET_VEHICLE_NODE_POSITION")]
#[doc(alias = "GetVehicleNodePosition")]
#[inline]
pub fn get_vehicle_node_position(p0: i32, p1: Any) {
    invoke(0xDB211E0471728D00, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::GET_VEHICLE_NODE_PROPERTIES` — Native ID `0x578EFCBCA05A775E` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetVehicleNodeProperties`
/// - C++ signature: `BOOL GET_VEHICLE_NODE_PROPERTIES(Vector3 p0, Any p1, Any p2)`
#[doc(alias = "GET_VEHICLE_NODE_PROPERTIES")]
#[doc(alias = "GetVehicleNodeProperties")]
#[inline]
pub fn get_vehicle_node_properties(p0: Vector3, p1: Any, p2: Any) -> bool {
    invoke(0x578EFCBCA05A775E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PATHFIND::IS_NAVMESH_LOADED_IN_AREA` — Native ID `0xC06F9D5A07EC3819` (`corroborated`).
///
/// - FiveM Lua alias: `IsNavmeshLoadedInArea`
/// - C++ signature: `BOOL IS_NAVMESH_LOADED_IN_AREA(Vector3 p0, Entity p1)`
#[doc(alias = "IS_NAVMESH_LOADED_IN_AREA")]
#[doc(alias = "IsNavmeshLoadedInArea")]
#[inline]
pub fn is_navmesh_loaded_in_area(p0: Vector3, p1: Entity) -> bool {
    invoke(0xC06F9D5A07EC3819, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::IS_POINT_ON_ROAD` — Native ID `0x03AC94F6EDA40B54` (`corroborated`).
///
/// - FiveM Lua alias: `IsPointOnRoad`
/// - C++ signature: `BOOL IS_POINT_ON_ROAD(Vector3 p0, Entity p1)`
#[doc(alias = "IS_POINT_ON_ROAD")]
#[doc(alias = "IsPointOnRoad")]
#[inline]
pub fn is_point_on_road(p0: Vector3, p1: Entity) -> bool {
    invoke(0x03AC94F6EDA40B54, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::IS_VEHICLE_NODE_ID_VALID` — Native ID `0x0B0F4C34A7D65FD5` (`corroborated`).
///
/// - FiveM Lua alias: `IsVehicleNodeIdValid`
/// - C++ signature: `BOOL IS_VEHICLE_NODE_ID_VALID(int p0)`
#[doc(alias = "IS_VEHICLE_NODE_ID_VALID")]
#[doc(alias = "IsVehicleNodeIdValid")]
#[inline]
pub fn is_vehicle_node_id_valid(p0: i32) -> bool {
    invoke(0x0B0F4C34A7D65FD5, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::NAVMESH_REQUEST_PATH` — Native ID `0x5DBFBFC6CB70DEE3` (`corroborated`).
///
/// - FiveM Lua alias: `NavmeshRequestPath`
/// - C++ signature: `int NAVMESH_REQUEST_PATH(Entity p0, Vector3 p1, Vector3 p2, int p3)`
#[doc(alias = "NAVMESH_REQUEST_PATH")]
#[doc(alias = "NavmeshRequestPath")]
#[inline]
pub fn navmesh_request_path(p0: Entity, p1: Vector3, p2: Vector3, p3: i32) -> i32 {
    invoke(0x5DBFBFC6CB70DEE3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PATHFIND::REMOVE_NAVMESH_BLOCKING_OBJECT` — Native ID `0x6A6A83F1B9C66587` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveNavmeshBlockingObject`
/// - C++ signature: `void REMOVE_NAVMESH_BLOCKING_OBJECT(Any p0)`
#[doc(alias = "REMOVE_NAVMESH_BLOCKING_OBJECT")]
#[doc(alias = "RemoveNavmeshBlockingObject")]
#[inline]
pub fn remove_navmesh_blocking_object(p0: Any) {
    invoke(0x6A6A83F1B9C66587, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::SIMULATED_ROUTE_GET_ETA` — Native ID `0x6111FBB121476EE9` (`inferred-medium`).
///
/// - FiveM Lua alias: `SimulatedRouteGetEta`
/// - C++ signature: `float SIMULATED_ROUTE_GET_ETA(int p0)`
#[doc(alias = "SIMULATED_ROUTE_GET_ETA")]
#[doc(alias = "SimulatedRouteGetEta")]
#[inline]
pub fn simulated_route_get_eta(p0: i32) -> f32 {
    invoke(0x6111FBB121476EE9, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::SIMULATED_ROUTE_IS_LOADED` — Native ID `0xC3486628DBF6EAFB` (`corroborated`).
///
/// - FiveM Lua alias: `SimulatedRouteIsLoaded`
/// - C++ signature: `BOOL SIMULATED_ROUTE_IS_LOADED(int p0)`
#[doc(alias = "SIMULATED_ROUTE_IS_LOADED")]
#[doc(alias = "SimulatedRouteIsLoaded")]
#[inline]
pub fn simulated_route_is_loaded(p0: i32) -> bool {
    invoke(0xC3486628DBF6EAFB, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::UPDATE_NAVMESH_BLOCKING_OBJECT` — Native ID `0xC0D6F978EF6166C8` (`corroborated`).
///
/// - FiveM Lua alias: `UpdateNavmeshBlockingObject`
/// - C++ signature: `void UPDATE_NAVMESH_BLOCKING_OBJECT(int p0, Vector3 p1, Vector3 p2, float p3, int p4)`
#[doc(alias = "UPDATE_NAVMESH_BLOCKING_OBJECT")]
#[doc(alias = "UpdateNavmeshBlockingObject")]
#[inline]
pub fn update_navmesh_blocking_object(p0: i32, p1: Vector3, p2: Vector3, p3: f32, p4: i32) {
    invoke(0xC0D6F978EF6166C8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PATHFIND::_0x0DA33E45F301059F` — Native ID `0x0DA33E45F301059F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0DA33E45F301059F`
/// - C++ signature: `int _0x0DA33E45F301059F()`
#[doc(alias = "_0x0DA33E45F301059F")]
#[doc(alias = "N_0x0DA33E45F301059F")]
#[inline]
pub fn _0x0da33e45f301059f() -> i32 {
    invoke(0x0DA33E45F301059F, |_| {})
}

/// `PATHFIND::_0x1460DCEE7DFF25A3` — Native ID `0x1460DCEE7DFF25A3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1460DCEE7DFF25A3`
/// - C++ signature: `int _0x1460DCEE7DFF25A3(int p0)`
#[doc(alias = "_0x1460DCEE7DFF25A3")]
#[doc(alias = "N_0x1460DCEE7DFF25A3")]
#[inline]
pub fn _0x1460dcee7dff25a3(p0: i32) -> i32 {
    invoke(0x1460DCEE7DFF25A3, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0x34F86AE695B4F660` — Native ID `0x34F86AE695B4F660` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x34F86AE695B4F660`
/// - C++ signature: `void _0x34F86AE695B4F660(int p0, Any p1)`
#[doc(alias = "_0x34F86AE695B4F660")]
#[doc(alias = "N_0x34F86AE695B4F660")]
#[inline]
pub fn _0x34f86ae695b4f660(p0: i32, p1: Any) {
    invoke(0x34F86AE695B4F660, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::_0x38C1AF6813EE286F` — Native ID `0x38C1AF6813EE286F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x38C1AF6813EE286F`
/// - C++ signature: `Entity _0x38C1AF6813EE286F(int p0)`
#[doc(alias = "_0x38C1AF6813EE286F")]
#[doc(alias = "N_0x38C1AF6813EE286F")]
#[inline]
pub fn _0x38c1af6813ee286f(p0: i32) -> Entity {
    invoke(0x38C1AF6813EE286F, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0x48F99BB6E9DD9D4D` — Native ID `0x48F99BB6E9DD9D4D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48F99BB6E9DD9D4D`
/// - C++ signature: `Hash _0x48F99BB6E9DD9D4D(Entity p0)`
#[doc(alias = "_0x48F99BB6E9DD9D4D")]
#[doc(alias = "N_0x48F99BB6E9DD9D4D")]
#[inline]
pub fn _0x48f99bb6e9dd9d4d(p0: Entity) -> Hash {
    invoke(0x48F99BB6E9DD9D4D, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0x53C4A60D683DA651` — Native ID `0x53C4A60D683DA651` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x53C4A60D683DA651`
/// - C++ signature: `Any _0x53C4A60D683DA651(int p0)`
#[doc(alias = "_0x53C4A60D683DA651")]
#[doc(alias = "N_0x53C4A60D683DA651")]
#[inline]
pub fn _0x53c4a60d683da651(p0: i32) -> Any {
    invoke(0x53C4A60D683DA651, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0x619D2A7C39F89B95` — Native ID `0x619D2A7C39F89B95` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x619D2A7C39F89B95`
/// - C++ signature: `int _0x619D2A7C39F89B95()`
#[doc(alias = "_0x619D2A7C39F89B95")]
#[doc(alias = "N_0x619D2A7C39F89B95")]
#[inline]
pub fn _0x619d2a7c39f89b95() -> i32 {
    invoke(0x619D2A7C39F89B95, |_| {})
}

/// `PATHFIND::_0x6220A49297974C21` — Native ID `0x6220A49297974C21` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6220A49297974C21`
/// - C++ signature: `Entity _0x6220A49297974C21(int p0)`
#[doc(alias = "_0x6220A49297974C21")]
#[doc(alias = "N_0x6220A49297974C21")]
#[inline]
pub fn _0x6220a49297974c21(p0: i32) -> Entity {
    invoke(0x6220A49297974C21, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0x6803B06A9E424E19` — Native ID `0x6803B06A9E424E19` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6803B06A9E424E19`
/// - C++ signature: `BOOL _0x6803B06A9E424E19()`
#[doc(alias = "_0x6803B06A9E424E19")]
#[doc(alias = "N_0x6803B06A9E424E19")]
#[inline]
pub fn _0x6803b06a9e424e19() -> bool {
    invoke(0x6803B06A9E424E19, |_| {})
}

/// `PATHFIND::_0x70B3F63F7CD86634` — Native ID `0x70B3F63F7CD86634` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x70B3F63F7CD86634`
/// - C++ signature: `Any _0x70B3F63F7CD86634(Vector3 p0)`
#[doc(alias = "_0x70B3F63F7CD86634")]
#[doc(alias = "N_0x70B3F63F7CD86634")]
#[inline]
pub fn _0x70b3f63f7cd86634(p0: Vector3) -> Any {
    invoke(0x70B3F63F7CD86634, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0x749C90C786F9A031` — Native ID `0x749C90C786F9A031` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x749C90C786F9A031`
/// - C++ signature: `int _0x749C90C786F9A031()`
#[doc(alias = "_0x749C90C786F9A031")]
#[doc(alias = "N_0x749C90C786F9A031")]
#[inline]
pub fn _0x749c90c786f9a031() -> i32 {
    invoke(0x749C90C786F9A031, |_| {})
}

/// `PATHFIND::_0x7B50C4B17652077A` — Native ID `0x7B50C4B17652077A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7B50C4B17652077A`
/// - C++ signature: `Entity _0x7B50C4B17652077A(Entity p0, Any p1)`
#[doc(alias = "_0x7B50C4B17652077A")]
#[doc(alias = "N_0x7B50C4B17652077A")]
#[inline]
pub fn _0x7b50c4b17652077a(p0: Entity, p1: Any) -> Entity {
    invoke(0x7B50C4B17652077A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::_0x7D0EAC92549AC8DD` — Native ID `0x7D0EAC92549AC8DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7D0EAC92549AC8DD`
/// - C++ signature: `Any _0x7D0EAC92549AC8DD()`
#[doc(alias = "_0x7D0EAC92549AC8DD")]
#[doc(alias = "N_0x7D0EAC92549AC8DD")]
#[inline]
pub fn _0x7d0eac92549ac8dd() -> Any {
    invoke(0x7D0EAC92549AC8DD, |_| {})
}

/// `PATHFIND::_0x84A07D673D6789C5` — Native ID `0x84A07D673D6789C5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x84A07D673D6789C5`
/// - C++ signature: `void _0x84A07D673D6789C5(int p0, int p1, int p2)`
#[doc(alias = "_0x84A07D673D6789C5")]
#[doc(alias = "N_0x84A07D673D6789C5")]
#[inline]
pub fn _0x84a07d673d6789c5(p0: i32, p1: i32, p2: i32) {
    invoke(0x84A07D673D6789C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PATHFIND::_0x8CAFBB99DFF17B5F` — Native ID `0x8CAFBB99DFF17B5F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8CAFBB99DFF17B5F`
/// - C++ signature: `Any _0x8CAFBB99DFF17B5F(int p0, int p1, BOOL p2)`
#[doc(alias = "_0x8CAFBB99DFF17B5F")]
#[doc(alias = "N_0x8CAFBB99DFF17B5F")]
#[inline]
pub fn _0x8cafbb99dff17b5f(p0: i32, p1: i32, p2: bool) -> Any {
    invoke(0x8CAFBB99DFF17B5F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PATHFIND::_0x8F82310ED7195F38` — Native ID `0x8F82310ED7195F38` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F82310ED7195F38`
/// - C++ signature: `Any _0x8F82310ED7195F38()`
#[doc(alias = "_0x8F82310ED7195F38")]
#[doc(alias = "N_0x8F82310ED7195F38")]
#[inline]
pub fn _0x8f82310ed7195f38() -> Any {
    invoke(0x8F82310ED7195F38, |_| {})
}

/// `PATHFIND::_0x95A9533DC8877A64` — Native ID `0x95A9533DC8877A64` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x95A9533DC8877A64`
/// - C++ signature: `void _0x95A9533DC8877A64(int p0, int p1)`
#[doc(alias = "_0x95A9533DC8877A64")]
#[doc(alias = "N_0x95A9533DC8877A64")]
#[inline]
pub fn _0x95a9533dc8877a64(p0: i32, p1: i32) {
    invoke(0x95A9533DC8877A64, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::_0xAEC2F0891F05374F` — Native ID `0xAEC2F0891F05374F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAEC2F0891F05374F`
/// - C++ signature: `Any _0xAEC2F0891F05374F(int p0, int p1, BOOL p2)`
#[doc(alias = "_0xAEC2F0891F05374F")]
#[doc(alias = "N_0xAEC2F0891F05374F")]
#[inline]
pub fn _0xaec2f0891f05374f(p0: i32, p1: i32, p2: bool) -> Any {
    invoke(0xAEC2F0891F05374F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PATHFIND::_0xB2D3D1F420EDAE03` — Native ID `0xB2D3D1F420EDAE03` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB2D3D1F420EDAE03`
/// - C++ signature: `Any _0xB2D3D1F420EDAE03(int p0)`
#[doc(alias = "_0xB2D3D1F420EDAE03")]
#[doc(alias = "N_0xB2D3D1F420EDAE03")]
#[inline]
pub fn _0xb2d3d1f420edae03(p0: i32) -> Any {
    invoke(0xB2D3D1F420EDAE03, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0xB444D69D74E254E2` — Native ID `0xB444D69D74E254E2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB444D69D74E254E2`
/// - C++ signature: `Any _0xB444D69D74E254E2(int p0)`
#[doc(alias = "_0xB444D69D74E254E2")]
#[doc(alias = "N_0xB444D69D74E254E2")]
#[inline]
pub fn _0xb444d69d74e254e2(p0: i32) -> Any {
    invoke(0xB444D69D74E254E2, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0xB735284B7A23BA3C` — Native ID `0xB735284B7A23BA3C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB735284B7A23BA3C`
/// - C++ signature: `Any _0xB735284B7A23BA3C(int p0, BOOL p1)`
#[doc(alias = "_0xB735284B7A23BA3C")]
#[doc(alias = "N_0xB735284B7A23BA3C")]
#[inline]
pub fn _0xb735284b7a23ba3c(p0: i32, p1: bool) -> Any {
    invoke(0xB735284B7A23BA3C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::_0xD095E8D9E0EB8FBE` — Native ID `0xD095E8D9E0EB8FBE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD095E8D9E0EB8FBE`
/// - C++ signature: `BOOL _0xD095E8D9E0EB8FBE()`
#[doc(alias = "_0xD095E8D9E0EB8FBE")]
#[doc(alias = "N_0xD095E8D9E0EB8FBE")]
#[inline]
pub fn _0xd095e8d9e0eb8fbe() -> bool {
    invoke(0xD095E8D9E0EB8FBE, |_| {})
}

/// `PATHFIND::_0xDD2D3F7F25C4288A` — Native ID `0xDD2D3F7F25C4288A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDD2D3F7F25C4288A`
/// - C++ signature: `Any _0xDD2D3F7F25C4288A()`
#[doc(alias = "_0xDD2D3F7F25C4288A")]
#[doc(alias = "N_0xDD2D3F7F25C4288A")]
#[inline]
pub fn _0xdd2d3f7f25c4288a() -> Any {
    invoke(0xDD2D3F7F25C4288A, |_| {})
}

/// `PATHFIND::_0xE3FF9B99DC3C21A1` — Native ID `0xE3FF9B99DC3C21A1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE3FF9B99DC3C21A1`
/// - C++ signature: `Any _0xE3FF9B99DC3C21A1(int p0)`
#[doc(alias = "_0xE3FF9B99DC3C21A1")]
#[doc(alias = "N_0xE3FF9B99DC3C21A1")]
#[inline]
pub fn _0xe3ff9b99dc3c21a1(p0: i32) -> Any {
    invoke(0xE3FF9B99DC3C21A1, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_0xEA14A239DDF47B1B` — Native ID `0xEA14A239DDF47B1B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA14A239DDF47B1B`
/// - C++ signature: `void _0xEA14A239DDF47B1B(int p0, int p1)`
#[doc(alias = "_0xEA14A239DDF47B1B")]
#[doc(alias = "N_0xEA14A239DDF47B1B")]
#[inline]
pub fn _0xea14a239ddf47b1b(p0: i32, p1: i32) {
    invoke(0xEA14A239DDF47B1B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::_0xF138ABC713B17A4C` — Native ID `0xF138ABC713B17A4C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF138ABC713B17A4C`
/// - C++ signature: `int _0xF138ABC713B17A4C()`
#[doc(alias = "_0xF138ABC713B17A4C")]
#[doc(alias = "N_0xF138ABC713B17A4C")]
#[inline]
pub fn _0xf138abc713b17a4c() -> i32 {
    invoke(0xF138ABC713B17A4C, |_| {})
}

/// `PATHFIND::_0xF4F166391FF105CB` — Native ID `0xF4F166391FF105CB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF4F166391FF105CB`
/// - C++ signature: `BOOL _0xF4F166391FF105CB()`
#[doc(alias = "_0xF4F166391FF105CB")]
#[doc(alias = "N_0xF4F166391FF105CB")]
#[inline]
pub fn _0xf4f166391ff105cb() -> bool {
    invoke(0xF4F166391FF105CB, |_| {})
}

/// `PATHFIND::_ADD_NAVMESH_BLOCKING_VOLUME` — Native ID `0xD0DD7829E638A982` (`guide`).
///
/// - FiveM Lua alias: `_AddNavmeshBlockingVolume`
/// - C++ signature: `BOOL _ADD_NAVMESH_BLOCKING_VOLUME(int p0, int p1)`
#[doc(alias = "_ADD_NAVMESH_BLOCKING_VOLUME")]
#[doc(alias = "_AddNavmeshBlockingVolume")]
#[inline]
pub fn _add_navmesh_blocking_volume(p0: i32, p1: i32) -> bool {
    invoke(0xD0DD7829E638A982, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::_GET_SPAWN_DATA_FOR_ROAD_NODE` — Native ID `0xA4747B395C86E46E` (`guide`).
///
/// - FiveM Lua alias: `_GetSpawnDataForRoadNode`
/// - C++ signature: `void _GET_SPAWN_DATA_FOR_ROAD_NODE(int p0, Vector3 p1, Any p2, Any p3)`
#[doc(alias = "_GET_SPAWN_DATA_FOR_ROAD_NODE")]
#[doc(alias = "_GetSpawnDataForRoadNode")]
#[inline]
pub fn _get_spawn_data_for_road_node(p0: i32, p1: Vector3, p2: Any, p3: Any) {
    invoke(0xA4747B395C86E46E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `PATHFIND::_NAVMESH_ACTIVATE_SWAP` — Native ID `0x26DEA6ED83CCB00B` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshActivateSwap`
/// - C++ signature: `int _NAVMESH_ACTIVATE_SWAP(Any p0)`
#[doc(alias = "_NAVMESH_ACTIVATE_SWAP")]
#[doc(alias = "_NavmeshActivateSwap")]
#[inline]
pub fn _navmesh_activate_swap(p0: Any) -> i32 {
    invoke(0x26DEA6ED83CCB00B, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_NAVMESH_CLEAR_REQUESTED_PATH` — Native ID `0x00888BD299E44E1E` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshClearRequestedPath`
/// - C++ signature: `BOOL _NAVMESH_CLEAR_REQUESTED_PATH(int p0)`
#[doc(alias = "_NAVMESH_CLEAR_REQUESTED_PATH")]
#[doc(alias = "_NavmeshClearRequestedPath")]
#[inline]
pub fn _navmesh_clear_requested_path(p0: i32) -> bool {
    invoke(0x00888BD299E44E1E, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_NAVMESH_DEACTIVATE_SWAP` — Native ID `0xFC4479F9AD84683D` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshDeactivateSwap`
/// - C++ signature: `int _NAVMESH_DEACTIVATE_SWAP(Any p0)`
#[doc(alias = "_NAVMESH_DEACTIVATE_SWAP")]
#[doc(alias = "_NavmeshDeactivateSwap")]
#[inline]
pub fn _navmesh_deactivate_swap(p0: Any) -> i32 {
    invoke(0xFC4479F9AD84683D, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_NAVMESH_IS_SWAP_ACTIVE` — Native ID `0xEA91A0BBA53F6BB3` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshIsSwapActive`
/// - C++ signature: `BOOL _NAVMESH_IS_SWAP_ACTIVE(Any p0)`
#[doc(alias = "_NAVMESH_IS_SWAP_ACTIVE")]
#[doc(alias = "_NavmeshIsSwapActive")]
#[inline]
pub fn _navmesh_is_swap_active(p0: Any) -> bool {
    invoke(0xEA91A0BBA53F6BB3, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_NAVMESH_REQUESTED_PATH_NUM_WAYPOINTS` — Native ID `0xF8FC2DD02B8F8DA1` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshRequestedPathNumWaypoints`
/// - C++ signature: `int _NAVMESH_REQUESTED_PATH_NUM_WAYPOINTS(int p0)`
#[doc(alias = "_NAVMESH_REQUESTED_PATH_NUM_WAYPOINTS")]
#[doc(alias = "_NavmeshRequestedPathNumWaypoints")]
#[inline]
pub fn _navmesh_requested_path_num_waypoints(p0: i32) -> i32 {
    invoke(0xF8FC2DD02B8F8DA1, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_NAVMESH_REQUESTED_PATH_QUERY_STATUS` — Native ID `0x11DD6E37C5F07D09` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshRequestedPathQueryStatus`
/// - C++ signature: `Hash _NAVMESH_REQUESTED_PATH_QUERY_STATUS(int p0)`
#[doc(alias = "_NAVMESH_REQUESTED_PATH_QUERY_STATUS")]
#[doc(alias = "_NavmeshRequestedPathQueryStatus")]
#[inline]
pub fn _navmesh_requested_path_query_status(p0: i32) -> Hash {
    invoke(0x11DD6E37C5F07D09, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_NAVMESH_REQUESTED_PATH_WAYPOINTS_FOUND` — Native ID `0xBEF1499677FF8891` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshRequestedPathWaypointsFound`
/// - C++ signature: `BOOL _NAVMESH_REQUESTED_PATH_WAYPOINTS_FOUND(int p0)`
#[doc(alias = "_NAVMESH_REQUESTED_PATH_WAYPOINTS_FOUND")]
#[doc(alias = "_NavmeshRequestedPathWaypointsFound")]
#[inline]
pub fn _navmesh_requested_path_waypoints_found(p0: i32) -> bool {
    invoke(0xBEF1499677FF8891, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_NAVMESH_REQUESTED_PATH_WAYPOINTS_TERRAIN` — Native ID `0x549D840509E30121` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshRequestedPathWaypointsTerrain`
/// - C++ signature: `int _NAVMESH_REQUESTED_PATH_WAYPOINTS_TERRAIN(int p0)`
#[doc(alias = "_NAVMESH_REQUESTED_PATH_WAYPOINTS_TERRAIN")]
#[doc(alias = "_NavmeshRequestedPathWaypointsTerrain")]
#[inline]
pub fn _navmesh_requested_path_waypoints_terrain(p0: i32) -> i32 {
    invoke(0x549D840509E30121, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_NAVMESH_REQUESTED_PATH_WAYPOINT_BY_INDEX` — Native ID `0x51A93756BCF07CE6` (`guide`).
///
/// - FiveM Lua alias: `_NavmeshRequestedPathWaypointByIndex`
/// - C++ signature: `Vector3 _NAVMESH_REQUESTED_PATH_WAYPOINT_BY_INDEX(int p0, int p1)`
#[doc(alias = "_NAVMESH_REQUESTED_PATH_WAYPOINT_BY_INDEX")]
#[doc(alias = "_NavmeshRequestedPathWaypointByIndex")]
#[inline]
pub fn _navmesh_requested_path_waypoint_by_index(p0: i32, p1: i32) -> Vector3 {
    invoke(0x51A93756BCF07CE6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::_REMOVE_NAVMESH_BLOCKING_VOLUME` — Native ID `0x3846911DD3783C1E` (`guide`).
///
/// - FiveM Lua alias: `_RemoveNavmeshBlockingVolume`
/// - C++ signature: `void _REMOVE_NAVMESH_BLOCKING_VOLUME(int p0)`
#[doc(alias = "_REMOVE_NAVMESH_BLOCKING_VOLUME")]
#[doc(alias = "_RemoveNavmeshBlockingVolume")]
#[inline]
pub fn _remove_navmesh_blocking_volume(p0: i32) {
    invoke(0x3846911DD3783C1E, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_SIMULATED_ROUTE_CREATE` — Native ID `0x547C02B702A44CA5` (`guide`).
///
/// - FiveM Lua alias: `_SimulatedRouteCreate`
/// - C++ signature: `int _SIMULATED_ROUTE_CREATE(Vector3 p0, Vector3 p1)`
#[doc(alias = "_SIMULATED_ROUTE_CREATE")]
#[doc(alias = "_SimulatedRouteCreate")]
#[inline]
pub fn _simulated_route_create(p0: Vector3, p1: Vector3) -> i32 {
    invoke(0x547C02B702A44CA5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PATHFIND::_SIMULATED_ROUTE_DELETE` — Native ID `0x04D9119AB6F82F1B` (`guide`).
///
/// - FiveM Lua alias: `_SimulatedRouteDelete`
/// - C++ signature: `void _SIMULATED_ROUTE_DELETE(int p0)`
#[doc(alias = "_SIMULATED_ROUTE_DELETE")]
#[doc(alias = "_SimulatedRouteDelete")]
#[inline]
pub fn _simulated_route_delete(p0: i32) {
    invoke(0x04D9119AB6F82F1B, |args| {
        push_arg(args, &p0);
    })
}

/// `PATHFIND::_SIMULATED_ROUTE_EXISTS` — Native ID `0x7280A1F49A57E694` (`guide`).
///
/// - FiveM Lua alias: `_SimulatedRouteExists`
/// - C++ signature: `BOOL _SIMULATED_ROUTE_EXISTS(int p0)`
#[doc(alias = "_SIMULATED_ROUTE_EXISTS")]
#[doc(alias = "_SimulatedRouteExists")]
#[inline]
pub fn _simulated_route_exists(p0: i32) -> bool {
    invoke(0x7280A1F49A57E694, |args| {
        push_arg(args, &p0);
    })
}
