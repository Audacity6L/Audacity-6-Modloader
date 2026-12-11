//! GTA VI `MISC` native functions (180 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `MISC::CLEAR_AREA` — Native ID `0x15882A4EC477D569` (`corroborated`).
///
/// - FiveM Lua alias: `ClearArea`
/// - C++ signature: `void CLEAR_AREA(Vector3 p0, float p1, int p2)`
#[doc(alias = "CLEAR_AREA")]
#[doc(alias = "ClearArea")]
#[inline]
pub fn clear_area(p0: Vector3, p1: f32, p2: i32) {
    invoke(0x15882A4EC477D569, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::CLEAR_OVERRIDE_WEATHER` — Native ID `0x9001C33C7F5C670E` (`corroborated`).
///
/// - FiveM Lua alias: `ClearOverrideWeather`
/// - C++ signature: `void CLEAR_OVERRIDE_WEATHER()`
#[doc(alias = "CLEAR_OVERRIDE_WEATHER")]
#[doc(alias = "ClearOverrideWeather")]
#[inline]
pub fn clear_override_weather() {
    invoke(0x9001C33C7F5C670E, |_| {})
}

/// `MISC::CLEAR_SCENARIO_SPAWN_HISTORY` — Native ID `0x06F0F25CE8AA699A` (`inferred-medium`).
///
/// - FiveM Lua alias: `ClearScenarioSpawnHistory`
/// - C++ signature: `void CLEAR_SCENARIO_SPAWN_HISTORY()`
#[doc(alias = "CLEAR_SCENARIO_SPAWN_HISTORY")]
#[doc(alias = "ClearScenarioSpawnHistory")]
#[inline]
pub fn clear_scenario_spawn_history() {
    invoke(0x06F0F25CE8AA699A, |_| {})
}

/// `MISC::CLEAR_WEATHER_TYPE_PERSIST` — Native ID `0xECE1B51627A201A3` (`corroborated`).
///
/// - FiveM Lua alias: `ClearWeatherTypePersist`
/// - C++ signature: `void CLEAR_WEATHER_TYPE_PERSIST()`
#[doc(alias = "CLEAR_WEATHER_TYPE_PERSIST")]
#[doc(alias = "ClearWeatherTypePersist")]
#[inline]
pub fn clear_weather_type_persist() {
    invoke(0xECE1B51627A201A3, |_| {})
}

/// `MISC::DELETE_INCIDENT` — Native ID `0x9551F511A302F0F2` (`corroborated`).
///
/// - FiveM Lua alias: `DeleteIncident`
/// - C++ signature: `void DELETE_INCIDENT(int p0)`
#[doc(alias = "DELETE_INCIDENT")]
#[doc(alias = "DeleteIncident")]
#[inline]
pub fn delete_incident(p0: i32) {
    invoke(0x9551F511A302F0F2, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::FIRE_SINGLE_BULLET` — Native ID `0x95D5986334365DE0` (`corroborated`).
///
/// - FiveM Lua alias: `FireSingleBullet`
/// - C++ signature: `void FIRE_SINGLE_BULLET(Any p0)`
#[doc(alias = "FIRE_SINGLE_BULLET")]
#[doc(alias = "FireSingleBullet")]
#[inline]
pub fn fire_single_bullet(p0: Any) {
    invoke(0x95D5986334365DE0, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::FORCE_LIGHTNING_FLASH` — Native ID `0xAEF05F7FC9624A4D` (`corroborated`).
///
/// - FiveM Lua alias: `ForceLightningFlash`
/// - C++ signature: `void FORCE_LIGHTNING_FLASH()`
#[doc(alias = "FORCE_LIGHTNING_FLASH")]
#[doc(alias = "ForceLightningFlash")]
#[inline]
pub fn force_lightning_flash() {
    invoke(0xAEF05F7FC9624A4D, |_| {})
}

/// `MISC::GET_ANGLE_BETWEEN_2D_VECTORS` — Native ID `0x79F684442F201E3B` (`corroborated`).
///
/// - FiveM Lua alias: `GetAngleBetween2dVectors`
/// - C++ signature: `float GET_ANGLE_BETWEEN_2D_VECTORS(float p0, float p1, float p2, float p3)`
#[doc(alias = "GET_ANGLE_BETWEEN_2D_VECTORS")]
#[doc(alias = "GetAngleBetween2dVectors")]
#[inline]
pub fn get_angle_between_2d_vectors(p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    invoke(0x79F684442F201E3B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MISC::GET_CITY_DENSITY` — Native ID `0x026AE368712401DA` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetCityDensity`
/// - C++ signature: `float GET_CITY_DENSITY()`
#[doc(alias = "GET_CITY_DENSITY")]
#[doc(alias = "GetCityDensity")]
#[inline]
pub fn get_city_density() -> f32 {
    invoke(0x026AE368712401DA, |_| {})
}

/// `MISC::GET_CLOSEST_POINT_ON_LINE` — Native ID `0x65313A107C5339A2` (`corroborated`).
///
/// - FiveM Lua alias: `GetClosestPointOnLine`
/// - C++ signature: `Vector3 GET_CLOSEST_POINT_ON_LINE(Vector3 p0, Vector3 p1, Vector3 p2, BOOL p3)`
#[doc(alias = "GET_CLOSEST_POINT_ON_LINE")]
#[doc(alias = "GetClosestPointOnLine")]
#[inline]
pub fn get_closest_point_on_line(p0: Vector3, p1: Vector3, p2: Vector3, p3: bool) -> Vector3 {
    invoke(0x65313A107C5339A2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MISC::GET_COORDS_OF_PROJECTILE_TYPE_WITHIN_DISTANCE` — Native ID `0x97EFAD2028C369F5` (`corroborated`).
///
/// - FiveM Lua alias: `GetCoordsOfProjectileTypeWithinDistance`
/// - C++ signature: `BOOL GET_COORDS_OF_PROJECTILE_TYPE_WITHIN_DISTANCE(Entity p0, Hash p1, float p2, Any p3, BOOL p4, BOOL p5)`
#[doc(alias = "GET_COORDS_OF_PROJECTILE_TYPE_WITHIN_DISTANCE")]
#[doc(alias = "GetCoordsOfProjectileTypeWithinDistance")]
#[inline]
pub fn get_coords_of_projectile_type_within_distance(p0: Entity, p1: Hash, p2: f32, p3: Any, p4: bool, p5: bool) -> bool {
    invoke(0x97EFAD2028C369F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `MISC::GET_CURR_WEATHER_STATE` — Native ID `0xCBD0EB0DF539864D` (`corroborated`).
///
/// - FiveM Lua alias: `GetCurrWeatherState`
/// - C++ signature: `void GET_CURR_WEATHER_STATE(Any p0, Any p1, Any p2)`
#[doc(alias = "GET_CURR_WEATHER_STATE")]
#[doc(alias = "GetCurrWeatherState")]
#[inline]
pub fn get_curr_weather_state(p0: Any, p1: Any, p2: Any) {
    invoke(0xCBD0EB0DF539864D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::GET_FRAME_COUNT` — Native ID `0x030EFF3E882056A7` (`corroborated`).
///
/// - FiveM Lua alias: `GetFrameCount`
/// - C++ signature: `int GET_FRAME_COUNT()`
#[doc(alias = "GET_FRAME_COUNT")]
#[doc(alias = "GetFrameCount")]
#[inline]
pub fn get_frame_count() -> i32 {
    invoke(0x030EFF3E882056A7, |_| {})
}

/// `MISC::GET_FRAME_TIME` — Native ID `0xEB31C3C7A18DFDD6` (`verified-high`).
///
/// - FiveM Lua alias: `GetFrameTime`
/// - C++ signature: `float GET_FRAME_TIME()`
#[doc(alias = "GET_FRAME_TIME")]
#[doc(alias = "GetFrameTime")]
#[inline]
pub fn get_frame_time() -> f32 {
    invoke(0xEB31C3C7A18DFDD6, |_| {})
}

/// `MISC::GET_GAME_TIMER` — Native ID `0x582C0998B0981713` (`verified-high`).
///
/// - FiveM Lua alias: `GetGameTimer`
/// - C++ signature: `int GET_GAME_TIMER()`
#[doc(alias = "GET_GAME_TIMER")]
#[doc(alias = "GetGameTimer")]
#[inline]
pub fn get_game_timer() -> i32 {
    invoke(0x582C0998B0981713, |_| {})
}

/// `MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD` — Native ID `0x9CE61954D5D63565` (`corroborated`).
///
/// - FiveM Lua alias: `GetGroundZAndNormalFor3dCoord`
/// - C++ signature: `BOOL GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(Vector3 p0, Any p1, Any p2)`
#[doc(alias = "GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD")]
#[doc(alias = "GetGroundZAndNormalFor3dCoord")]
#[inline]
pub fn get_ground_z_and_normal_for_3d_coord(p0: Vector3, p1: Any, p2: Any) -> bool {
    invoke(0x9CE61954D5D63565, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::GET_HASH_KEY` — Native ID `0x36D40BF6D8EA1B16` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetHashKey`
/// - C++ signature: `Hash GET_HASH_KEY(Any p0)`
#[doc(alias = "GET_HASH_KEY")]
#[doc(alias = "GetHashKey")]
#[inline]
pub fn get_hash_key(p0: Any) -> Hash {
    invoke(0x36D40BF6D8EA1B16, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::GET_HEADING_FROM_VECTOR_2D` — Native ID `0x06D8E39DC72ADFD0` (`corroborated`).
///
/// - FiveM Lua alias: `GetHeadingFromVector2d`
/// - C++ signature: `float GET_HEADING_FROM_VECTOR_2D(float p0, float p1)`
#[doc(alias = "GET_HEADING_FROM_VECTOR_2D")]
#[doc(alias = "GetHeadingFromVector2d")]
#[inline]
pub fn get_heading_from_vector_2d(p0: f32, p1: f32) -> f32 {
    invoke(0x06D8E39DC72ADFD0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::GET_LINE_PLANE_INTERSECTION` — Native ID `0x3BD7DA745495FB31` (`corroborated`).
///
/// - FiveM Lua alias: `GetLinePlaneIntersection`
/// - C++ signature: `BOOL GET_LINE_PLANE_INTERSECTION(Vector3 p0, Vector3 p1, Vector3 p2, Vector3 p3, Any p4)`
#[doc(alias = "GET_LINE_PLANE_INTERSECTION")]
#[doc(alias = "GetLinePlaneIntersection")]
#[inline]
pub fn get_line_plane_intersection(p0: Vector3, p1: Vector3, p2: Vector3, p3: Vector3, p4: Any) -> bool {
    invoke(0x3BD7DA745495FB31, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `MISC::GET_MODEL_DIMENSIONS` — Native ID `0x2FAB58182347222A` (`corroborated`).
///
/// - FiveM Lua alias: `GetModelDimensions`
/// - C++ signature: `void GET_MODEL_DIMENSIONS(Hash p0, Any p1, Any p2)`
#[doc(alias = "GET_MODEL_DIMENSIONS")]
#[doc(alias = "GetModelDimensions")]
#[inline]
pub fn get_model_dimensions(p0: Hash, p1: Any, p2: Any) {
    invoke(0x2FAB58182347222A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::GET_NEXT_WEATHER_TYPE_HASH_NAME` — Native ID `0x09D5557CAEFDE2C9` (`corroborated`).
///
/// - FiveM Lua alias: `GetNextWeatherTypeHashName`
/// - C++ signature: `Hash GET_NEXT_WEATHER_TYPE_HASH_NAME()`
#[doc(alias = "GET_NEXT_WEATHER_TYPE_HASH_NAME")]
#[doc(alias = "GetNextWeatherTypeHashName")]
#[inline]
pub fn get_next_weather_type_hash_name() -> Hash {
    invoke(0x09D5557CAEFDE2C9, |_| {})
}

/// `MISC::GET_PREV_WEATHER_TYPE_HASH_NAME` — Native ID `0x4358CD16B414BD51` (`corroborated`).
///
/// - FiveM Lua alias: `GetPrevWeatherTypeHashName`
/// - C++ signature: `Hash GET_PREV_WEATHER_TYPE_HASH_NAME()`
#[doc(alias = "GET_PREV_WEATHER_TYPE_HASH_NAME")]
#[doc(alias = "GetPrevWeatherTypeHashName")]
#[inline]
pub fn get_prev_weather_type_hash_name() -> Hash {
    invoke(0x4358CD16B414BD51, |_| {})
}

/// `MISC::GET_PROJECTILE_OF_PROJECTILE_TYPE_WITHIN_DISTANCE` — Native ID `0x9EFA59526A876795` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetProjectileOfProjectileTypeWithinDistance`
/// - C++ signature: `BOOL GET_PROJECTILE_OF_PROJECTILE_TYPE_WITHIN_DISTANCE(Entity p0, Hash p1, float p2, Any p3, Any p4, BOOL p5, BOOL p6)`
#[doc(alias = "GET_PROJECTILE_OF_PROJECTILE_TYPE_WITHIN_DISTANCE")]
#[doc(alias = "GetProjectileOfProjectileTypeWithinDistance")]
#[inline]
pub fn get_projectile_of_projectile_type_within_distance(p0: Entity, p1: Hash, p2: f32, p3: Any, p4: Any, p5: bool, p6: bool) -> bool {
    invoke(0x9EFA59526A876795, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `MISC::GET_RAIN_LEVEL` — Native ID `0x3ECFDDB46CE4A0B3` (`corroborated`).
///
/// - FiveM Lua alias: `GetRainLevel`
/// - C++ signature: `float GET_RAIN_LEVEL()`
#[doc(alias = "GET_RAIN_LEVEL")]
#[doc(alias = "GetRainLevel")]
#[inline]
pub fn get_rain_level() -> f32 {
    invoke(0x3ECFDDB46CE4A0B3, |_| {})
}

/// `MISC::GET_REAL_WORLD_TIME` — Native ID `0x7F4740FDD1FC90FB` (`corroborated`).
///
/// - FiveM Lua alias: `GetRealWorldTime`
/// - C++ signature: `Hash GET_REAL_WORLD_TIME()`
#[doc(alias = "GET_REAL_WORLD_TIME")]
#[doc(alias = "GetRealWorldTime")]
#[inline]
pub fn get_real_world_time() -> Hash {
    invoke(0x7F4740FDD1FC90FB, |_| {})
}

/// `MISC::GET_SCRIPT_TIME_WITHIN_FRAME_IN_MICROSECONDS` — Native ID `0x3A7999839CDE6897` (`corroborated`).
///
/// - FiveM Lua alias: `GetScriptTimeWithinFrameInMicroseconds`
/// - C++ signature: `float GET_SCRIPT_TIME_WITHIN_FRAME_IN_MICROSECONDS()`
#[doc(alias = "GET_SCRIPT_TIME_WITHIN_FRAME_IN_MICROSECONDS")]
#[doc(alias = "GetScriptTimeWithinFrameInMicroseconds")]
#[inline]
pub fn get_script_time_within_frame_in_microseconds() -> f32 {
    invoke(0x3A7999839CDE6897, |_| {})
}

/// `MISC::GET_SNOW_LEVEL` — Native ID `0xBE41E8F6E1A28D8F` (`corroborated`).
///
/// - FiveM Lua alias: `GetSnowLevel`
/// - C++ signature: `float GET_SNOW_LEVEL()`
#[doc(alias = "GET_SNOW_LEVEL")]
#[doc(alias = "GetSnowLevel")]
#[inline]
pub fn get_snow_level() -> f32 {
    invoke(0xBE41E8F6E1A28D8F, |_| {})
}

/// `MISC::GET_SYSTEM_TIME` — Native ID `0xE81CA5834180DDAB` (`corroborated`).
///
/// - FiveM Lua alias: `GetSystemTime`
/// - C++ signature: `int GET_SYSTEM_TIME()`
#[doc(alias = "GET_SYSTEM_TIME")]
#[doc(alias = "GetSystemTime")]
#[inline]
pub fn get_system_time() -> i32 {
    invoke(0xE81CA5834180DDAB, |_| {})
}

/// `MISC::GET_SYSTEM_TIME_STEP` — Native ID `0x51C501E3C0CE8D01` (`corroborated`).
///
/// - FiveM Lua alias: `GetSystemTimeStep`
/// - C++ signature: `float GET_SYSTEM_TIME_STEP()`
#[doc(alias = "GET_SYSTEM_TIME_STEP")]
#[doc(alias = "GetSystemTimeStep")]
#[inline]
pub fn get_system_time_step() -> f32 {
    invoke(0x51C501E3C0CE8D01, |_| {})
}

/// `MISC::GET_WIND_SPEED` — Native ID `0xFBEEAF5B004818B1` (`corroborated`).
///
/// - FiveM Lua alias: `GetWindSpeed`
/// - C++ signature: `float GET_WIND_SPEED()`
#[doc(alias = "GET_WIND_SPEED")]
#[doc(alias = "GetWindSpeed")]
#[inline]
pub fn get_wind_speed() -> f32 {
    invoke(0xFBEEAF5B004818B1, |_| {})
}

/// `MISC::HAS_BULLET_IMPACTED_IN_AREA` — Native ID `0x30BEE7EB3EAC1A43` (`corroborated`).
///
/// - FiveM Lua alias: `HasBulletImpactedInArea`
/// - C++ signature: `BOOL HAS_BULLET_IMPACTED_IN_AREA(Vector3 p0, float p1, BOOL p2, BOOL p3)`
#[doc(alias = "HAS_BULLET_IMPACTED_IN_AREA")]
#[doc(alias = "HasBulletImpactedInArea")]
#[inline]
pub fn has_bullet_impacted_in_area(p0: Vector3, p1: f32, p2: bool, p3: bool) -> bool {
    invoke(0x30BEE7EB3EAC1A43, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MISC::IS_BULLET_IN_AREA` — Native ID `0x788D286139AD02CF` (`corroborated`).
///
/// - FiveM Lua alias: `IsBulletInArea`
/// - C++ signature: `BOOL IS_BULLET_IN_AREA(Vector3 p0, float p1, BOOL p2)`
#[doc(alias = "IS_BULLET_IN_AREA")]
#[doc(alias = "IsBulletInArea")]
#[inline]
pub fn is_bullet_in_area(p0: Vector3, p1: f32, p2: bool) -> bool {
    invoke(0x788D286139AD02CF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::IS_INCIDENT_VALID` — Native ID `0x2BEDDB95C60D4E45` (`corroborated`).
///
/// - FiveM Lua alias: `IsIncidentValid`
/// - C++ signature: `BOOL IS_INCIDENT_VALID(int p0, BOOL p1)`
#[doc(alias = "IS_INCIDENT_VALID")]
#[doc(alias = "IsIncidentValid")]
#[inline]
pub fn is_incident_valid(p0: i32, p1: bool) -> bool {
    invoke(0x2BEDDB95C60D4E45, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::IS_POSITION_OCCUPIED` — Native ID `0xBC7CEFEA7DA35C12` (`corroborated`).
///
/// - FiveM Lua alias: `IsPositionOccupied`
/// - C++ signature: `BOOL IS_POSITION_OCCUPIED(Vector3 p0, float p1, BOOL p2, BOOL p3, BOOL p4, BOOL p5, BOOL p6, Entity p7, BOOL p8)`
#[doc(alias = "IS_POSITION_OCCUPIED")]
#[doc(alias = "IsPositionOccupied")]
#[inline]
pub fn is_position_occupied(p0: Vector3, p1: f32, p2: bool, p3: bool, p4: bool, p5: bool, p6: bool, p7: Entity, p8: bool) -> bool {
    invoke(0xBC7CEFEA7DA35C12, |args| {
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

/// `MISC::IS_PROJECTILE_IN_AREA` — Native ID `0x020376BEFA4FF9E1` (`corroborated`).
///
/// - FiveM Lua alias: `IsProjectileInArea`
/// - C++ signature: `BOOL IS_PROJECTILE_IN_AREA(Vector3 p0, Vector3 p1, BOOL p2)`
#[doc(alias = "IS_PROJECTILE_IN_AREA")]
#[doc(alias = "IsProjectileInArea")]
#[inline]
pub fn is_projectile_in_area(p0: Vector3, p1: Vector3, p2: bool) -> bool {
    invoke(0x020376BEFA4FF9E1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::IS_PROJECTILE_TYPE_IN_AREA` — Native ID `0x1EBDCA38FB69A046` (`corroborated`).
///
/// - FiveM Lua alias: `IsProjectileTypeInArea`
/// - C++ signature: `BOOL IS_PROJECTILE_TYPE_IN_AREA(Vector3 p0, Vector3 p1, Hash p2, BOOL p3)`
#[doc(alias = "IS_PROJECTILE_TYPE_IN_AREA")]
#[doc(alias = "IsProjectileTypeInArea")]
#[inline]
pub fn is_projectile_type_in_area(p0: Vector3, p1: Vector3, p2: Hash, p3: bool) -> bool {
    invoke(0x1EBDCA38FB69A046, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MISC::IS_PROJECTILE_TYPE_WITHIN_DISTANCE` — Native ID `0x26129B3B0AE36455` (`corroborated`).
///
/// - FiveM Lua alias: `IsProjectileTypeWithinDistance`
/// - C++ signature: `BOOL IS_PROJECTILE_TYPE_WITHIN_DISTANCE(Vector3 p0, Hash p1, float p2, BOOL p3)`
#[doc(alias = "IS_PROJECTILE_TYPE_WITHIN_DISTANCE")]
#[doc(alias = "IsProjectileTypeWithinDistance")]
#[inline]
pub fn is_projectile_type_within_distance(p0: Vector3, p1: Hash, p2: f32, p3: bool) -> bool {
    invoke(0x26129B3B0AE36455, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MISC::NETWORK_SET_SCRIPT_IS_SAFE_FOR_NETWORK_GAME` — Native ID `0x7A229EFFC2F1539C` (`corroborated`).
///
/// - FiveM Lua alias: `NetworkSetScriptIsSafeForNetworkGame`
/// - C++ signature: `void NETWORK_SET_SCRIPT_IS_SAFE_FOR_NETWORK_GAME()`
#[doc(alias = "NETWORK_SET_SCRIPT_IS_SAFE_FOR_NETWORK_GAME")]
#[doc(alias = "NetworkSetScriptIsSafeForNetworkGame")]
#[inline]
pub fn network_set_script_is_safe_for_network_game() {
    invoke(0x7A229EFFC2F1539C, |_| {})
}

/// `MISC::REMOVE_DISPATCH_SPAWN_BLOCKING_AREA` — Native ID `0x797223A4B608AE09` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveDispatchSpawnBlockingArea`
/// - C++ signature: `void REMOVE_DISPATCH_SPAWN_BLOCKING_AREA(int p0)`
#[doc(alias = "REMOVE_DISPATCH_SPAWN_BLOCKING_AREA")]
#[doc(alias = "RemoveDispatchSpawnBlockingArea")]
#[inline]
pub fn remove_dispatch_spawn_blocking_area(p0: i32) {
    invoke(0x797223A4B608AE09, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_CURR_WEATHER_STATE` — Native ID `0x5E2192A205C1C357` (`corroborated`).
///
/// - FiveM Lua alias: `SetCurrWeatherState`
/// - C++ signature: `void SET_CURR_WEATHER_STATE(Hash p0, Hash p1, float p2, BOOL p3)`
#[doc(alias = "SET_CURR_WEATHER_STATE")]
#[doc(alias = "SetCurrWeatherState")]
#[inline]
pub fn set_curr_weather_state(p0: Hash, p1: Hash, p2: f32, p3: bool) {
    invoke(0x5E2192A205C1C357, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MISC::SET_GAME_PAUSED` — Native ID `0xD74E21B50513F772` (`corroborated`).
///
/// - FiveM Lua alias: `SetGamePaused`
/// - C++ signature: `void SET_GAME_PAUSED(BOOL p0)`
#[doc(alias = "SET_GAME_PAUSED")]
#[doc(alias = "SetGamePaused")]
#[inline]
pub fn set_game_paused(p0: bool) {
    invoke(0xD74E21B50513F772, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_GRAVITY_LEVEL` — Native ID `0x469B4D7149A5CD26` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetGravityLevel`
/// - C++ signature: `void SET_GRAVITY_LEVEL(int p0)`
#[doc(alias = "SET_GRAVITY_LEVEL")]
#[doc(alias = "SetGravityLevel")]
#[inline]
pub fn set_gravity_level(p0: i32) {
    invoke(0x469B4D7149A5CD26, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_MISSION_FLAG` — Native ID `0xA57D0A7C46C570F5` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetMissionFlag`
/// - C++ signature: `void SET_MISSION_FLAG(BOOL p0)`
#[doc(alias = "SET_MISSION_FLAG")]
#[doc(alias = "SetMissionFlag")]
#[inline]
pub fn set_mission_flag(p0: bool) {
    invoke(0xA57D0A7C46C570F5, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_RAIN` — Native ID `0xD97CF029E6C203FA` (`corroborated`).
///
/// - FiveM Lua alias: `SetRain`
/// - C++ signature: `void SET_RAIN(float p0)`
#[doc(alias = "SET_RAIN")]
#[doc(alias = "SetRain")]
#[inline]
pub fn set_rain(p0: f32) {
    invoke(0xD97CF029E6C203FA, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_RANDOM_WEATHER_TYPE` — Native ID `0x1354C38D91A58041` (`corroborated`).
///
/// - FiveM Lua alias: `SetRandomWeatherType`
/// - C++ signature: `void SET_RANDOM_WEATHER_TYPE(BOOL p0, BOOL p1)`
#[doc(alias = "SET_RANDOM_WEATHER_TYPE")]
#[doc(alias = "SetRandomWeatherType")]
#[inline]
pub fn set_random_weather_type(p0: bool, p1: bool) {
    invoke(0x1354C38D91A58041, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::SET_STUNT_JUMPS_CAN_TRIGGER` — Native ID `0x58B086DFD377A745` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetStuntJumpsCanTrigger`
/// - C++ signature: `void SET_STUNT_JUMPS_CAN_TRIGGER(BOOL p0)`
#[doc(alias = "SET_STUNT_JUMPS_CAN_TRIGGER")]
#[doc(alias = "SetStuntJumpsCanTrigger")]
#[inline]
pub fn set_stunt_jumps_can_trigger(p0: bool) {
    invoke(0x58B086DFD377A745, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_THIS_SCRIPT_CAN_BE_PAUSED` — Native ID `0x860915E7CDEAC891` (`corroborated`).
///
/// - FiveM Lua alias: `SetThisScriptCanBePaused`
/// - C++ signature: `void SET_THIS_SCRIPT_CAN_BE_PAUSED(BOOL p0)`
#[doc(alias = "SET_THIS_SCRIPT_CAN_BE_PAUSED")]
#[doc(alias = "SetThisScriptCanBePaused")]
#[inline]
pub fn set_this_script_can_be_paused(p0: bool) {
    invoke(0x860915E7CDEAC891, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_TIME_SCALE` — Native ID `0xAF7AB7A9697D509F` (`corroborated`).
///
/// - FiveM Lua alias: `SetTimeScale`
/// - C++ signature: `void SET_TIME_SCALE(float p0)`
#[doc(alias = "SET_TIME_SCALE")]
#[doc(alias = "SetTimeScale")]
#[inline]
pub fn set_time_scale(p0: f32) {
    invoke(0xAF7AB7A9697D509F, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_WEATHER_TYPE` — Native ID `0x01F6A4A5A6E8B0E5` (`verified-high`).
///
/// - FiveM Lua alias: `SetWeatherType`
/// - C++ signature: `void SET_WEATHER_TYPE(Hash p0, BOOL p1, BOOL p2, BOOL p3, float p4, BOOL p5, BOOL p6)`
#[doc(alias = "SET_WEATHER_TYPE")]
#[doc(alias = "SetWeatherType")]
#[inline]
pub fn set_weather_type(p0: Hash, p1: bool, p2: bool, p3: bool, p4: f32, p5: bool, p6: bool) {
    invoke(0x01F6A4A5A6E8B0E5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `MISC::SET_WIND_DIRECTION` — Native ID `0xA0A82DD5D52BBF6E` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetWindDirection`
/// - C++ signature: `void SET_WIND_DIRECTION(float p0)`
#[doc(alias = "SET_WIND_DIRECTION")]
#[doc(alias = "SetWindDirection")]
#[inline]
pub fn set_wind_direction(p0: f32) {
    invoke(0xA0A82DD5D52BBF6E, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SET_WIND_SPEED` — Native ID `0x23FB56602FF3D27D` (`corroborated`).
///
/// - FiveM Lua alias: `SetWindSpeed`
/// - C++ signature: `void SET_WIND_SPEED(float p0)`
#[doc(alias = "SET_WIND_SPEED")]
#[doc(alias = "SetWindSpeed")]
#[inline]
pub fn set_wind_speed(p0: f32) {
    invoke(0x23FB56602FF3D27D, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::SHOOT_SINGLE_BULLET_BETWEEN_COORDS` — Native ID `0x389F90D37989AB34` (`corroborated`).
///
/// - FiveM Lua alias: `ShootSingleBulletBetweenCoords`
/// - C++ signature: `void SHOOT_SINGLE_BULLET_BETWEEN_COORDS(Vector3 p0, Vector3 p1, int p2, BOOL p3, Hash p4, Entity p5, BOOL p6, float p7, BOOL p8)`
#[doc(alias = "SHOOT_SINGLE_BULLET_BETWEEN_COORDS")]
#[doc(alias = "ShootSingleBulletBetweenCoords")]
#[inline]
pub fn shoot_single_bullet_between_coords(p0: Vector3, p1: Vector3, p2: i32, p3: bool, p4: Hash, p5: Entity, p6: bool, p7: f32, p8: bool) {
    invoke(0x389F90D37989AB34, |args| {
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

/// `MISC::SHOOT_SINGLE_BULLET_BETWEEN_COORDS_IGNORE_ENTITY` — Native ID `0xF485D0741C588BD1` (`corroborated`).
///
/// - FiveM Lua alias: `ShootSingleBulletBetweenCoordsIgnoreEntity`
/// - C++ signature: `void SHOOT_SINGLE_BULLET_BETWEEN_COORDS_IGNORE_ENTITY(Vector3 p0, Vector3 p1, int p2, BOOL p3, Hash p4, Entity p5, BOOL p6, float p7, BOOL p8, Entity p9, Entity p10)`
#[doc(alias = "SHOOT_SINGLE_BULLET_BETWEEN_COORDS_IGNORE_ENTITY")]
#[doc(alias = "ShootSingleBulletBetweenCoordsIgnoreEntity")]
#[inline]
pub fn shoot_single_bullet_between_coords_ignore_entity(p0: Vector3, p1: Vector3, p2: i32, p3: bool, p4: Hash, p5: Entity, p6: bool, p7: f32, p8: bool, p9: Entity, p10: Entity) {
    invoke(0xF485D0741C588BD1, |args| {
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

/// `MISC::SHOOT_SINGLE_BULLET_BETWEEN_COORDS_IGNORE_ENTITY_NEW` — Native ID `0x8BF8F9B5401A8A91` (`corroborated`).
///
/// - FiveM Lua alias: `ShootSingleBulletBetweenCoordsIgnoreEntityNew`
/// - C++ signature: `void SHOOT_SINGLE_BULLET_BETWEEN_COORDS_IGNORE_ENTITY_NEW(Vector3 p0, Vector3 p1, int p2, BOOL p3, Hash p4, Entity p5, BOOL p6, float p7, Entity p8, BOOL p9, BOOL p10, BOOL p11, Entity p12)`
#[doc(alias = "SHOOT_SINGLE_BULLET_BETWEEN_COORDS_IGNORE_ENTITY_NEW")]
#[doc(alias = "ShootSingleBulletBetweenCoordsIgnoreEntityNew")]
#[inline]
pub fn shoot_single_bullet_between_coords_ignore_entity_new(p0: Vector3, p1: Vector3, p2: i32, p3: bool, p4: Hash, p5: Entity, p6: bool, p7: f32, p8: Entity, p9: bool, p10: bool, p11: bool, p12: Entity) {
    invoke(0x8BF8F9B5401A8A91, |args| {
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

/// `MISC::SHOULD_USE_METRIC_MEASUREMENTS` — Native ID `0xFCB571B66B36854D` (`inferred-medium`).
///
/// - FiveM Lua alias: `ShouldUseMetricMeasurements`
/// - C++ signature: `BOOL SHOULD_USE_METRIC_MEASUREMENTS()`
#[doc(alias = "SHOULD_USE_METRIC_MEASUREMENTS")]
#[doc(alias = "ShouldUseMetricMeasurements")]
#[inline]
pub fn should_use_metric_measurements() -> bool {
    invoke(0xFCB571B66B36854D, |_| {})
}

/// `MISC::WATER_OVERRIDE_SET_STRENGTH` — Native ID `0x4D39395F74FBE457` (`inferred-medium`).
///
/// - FiveM Lua alias: `WaterOverrideSetStrength`
/// - C++ signature: `void WATER_OVERRIDE_SET_STRENGTH(float p0)`
#[doc(alias = "WATER_OVERRIDE_SET_STRENGTH")]
#[doc(alias = "WaterOverrideSetStrength")]
#[inline]
pub fn water_override_set_strength(p0: f32) {
    invoke(0x4D39395F74FBE457, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x03EA8FCE23FA8479` — Native ID `0x03EA8FCE23FA8479` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x03EA8FCE23FA8479`
/// - C++ signature: `int _0x03EA8FCE23FA8479()`
#[doc(alias = "_0x03EA8FCE23FA8479")]
#[doc(alias = "N_0x03EA8FCE23FA8479")]
#[inline]
pub fn _0x03ea8fce23fa8479() -> i32 {
    invoke(0x03EA8FCE23FA8479, |_| {})
}

/// `MISC::_0x058300C864B3A9B4` — Native ID `0x058300C864B3A9B4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x058300C864B3A9B4`
/// - C++ signature: `void _0x058300C864B3A9B4(int p0, float p1, BOOL p2)`
#[doc(alias = "_0x058300C864B3A9B4")]
#[doc(alias = "N_0x058300C864B3A9B4")]
#[inline]
pub fn _0x058300c864b3a9b4(p0: i32, p1: f32, p2: bool) {
    invoke(0x058300C864B3A9B4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x06453B8AE7AE3E39` — Native ID `0x06453B8AE7AE3E39` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x06453B8AE7AE3E39`
/// - C++ signature: `int _0x06453B8AE7AE3E39(int p0, int p1, Any p2)`
#[doc(alias = "_0x06453B8AE7AE3E39")]
#[doc(alias = "N_0x06453B8AE7AE3E39")]
#[inline]
pub fn _0x06453b8ae7ae3e39(p0: i32, p1: i32, p2: Any) -> i32 {
    invoke(0x06453B8AE7AE3E39, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x075570F6E288FDC5` — Native ID `0x075570F6E288FDC5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x075570F6E288FDC5`
/// - C++ signature: `void _0x075570F6E288FDC5(int p0)`
#[doc(alias = "_0x075570F6E288FDC5")]
#[doc(alias = "N_0x075570F6E288FDC5")]
#[inline]
pub fn _0x075570f6e288fdc5(p0: i32) {
    invoke(0x075570F6E288FDC5, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x0A448C7BE12A8065` — Native ID `0x0A448C7BE12A8065` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0A448C7BE12A8065`
/// - C++ signature: `void _0x0A448C7BE12A8065(Any p0)`
#[doc(alias = "_0x0A448C7BE12A8065")]
#[doc(alias = "N_0x0A448C7BE12A8065")]
#[inline]
pub fn _0x0a448c7be12a8065(p0: Any) {
    invoke(0x0A448C7BE12A8065, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x0ACC0AA2A49B0ABF` — Native ID `0x0ACC0AA2A49B0ABF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0ACC0AA2A49B0ABF`
/// - C++ signature: `Hash _0x0ACC0AA2A49B0ABF(int p0, int p1)`
#[doc(alias = "_0x0ACC0AA2A49B0ABF")]
#[doc(alias = "N_0x0ACC0AA2A49B0ABF")]
#[inline]
pub fn _0x0acc0aa2a49b0abf(p0: i32, p1: i32) -> Hash {
    invoke(0x0ACC0AA2A49B0ABF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x0E21C2761D0FB0EB` — Native ID `0x0E21C2761D0FB0EB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0E21C2761D0FB0EB`
/// - C++ signature: `int _0x0E21C2761D0FB0EB(Hash p0, int p1)`
#[doc(alias = "_0x0E21C2761D0FB0EB")]
#[doc(alias = "N_0x0E21C2761D0FB0EB")]
#[inline]
pub fn _0x0e21c2761d0fb0eb(p0: Hash, p1: i32) -> i32 {
    invoke(0x0E21C2761D0FB0EB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x128B4AF1E366DE4D` — Native ID `0x128B4AF1E366DE4D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x128B4AF1E366DE4D`
/// - C++ signature: `int _0x128B4AF1E366DE4D()`
#[doc(alias = "_0x128B4AF1E366DE4D")]
#[doc(alias = "N_0x128B4AF1E366DE4D")]
#[inline]
pub fn _0x128b4af1e366de4d() -> i32 {
    invoke(0x128B4AF1E366DE4D, |_| {})
}

/// `MISC::_0x1911CB718B03970E` — Native ID `0x1911CB718B03970E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1911CB718B03970E`
/// - C++ signature: `void _0x1911CB718B03970E(int p0)`
#[doc(alias = "_0x1911CB718B03970E")]
#[doc(alias = "N_0x1911CB718B03970E")]
#[inline]
pub fn _0x1911cb718b03970e(p0: i32) {
    invoke(0x1911CB718B03970E, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x1B2FD25990E7ED74` — Native ID `0x1B2FD25990E7ED74` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1B2FD25990E7ED74`
/// - C++ signature: `void _0x1B2FD25990E7ED74(Any p0, Any p1, BOOL p2)`
#[doc(alias = "_0x1B2FD25990E7ED74")]
#[doc(alias = "N_0x1B2FD25990E7ED74")]
#[inline]
pub fn _0x1b2fd25990e7ed74(p0: Any, p1: Any, p2: bool) {
    invoke(0x1B2FD25990E7ED74, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x1DB7C07A600EA75A` — Native ID `0x1DB7C07A600EA75A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1DB7C07A600EA75A`
/// - C++ signature: `void _0x1DB7C07A600EA75A(float p0, Any p1, Any p2, Any p3, Entity p4, BOOL p5)`
#[doc(alias = "_0x1DB7C07A600EA75A")]
#[doc(alias = "N_0x1DB7C07A600EA75A")]
#[inline]
pub fn _0x1db7c07a600ea75a(p0: f32, p1: Any, p2: Any, p3: Any, p4: Entity, p5: bool) {
    invoke(0x1DB7C07A600EA75A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `MISC::_0x21657BA953693A3B` — Native ID `0x21657BA953693A3B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x21657BA953693A3B`
/// - C++ signature: `Any _0x21657BA953693A3B(Entity p0)`
#[doc(alias = "_0x21657BA953693A3B")]
#[doc(alias = "N_0x21657BA953693A3B")]
#[inline]
pub fn _0x21657ba953693a3b(p0: Entity) -> Any {
    invoke(0x21657BA953693A3B, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x21BDB85D84375015` — Native ID `0x21BDB85D84375015` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x21BDB85D84375015`
/// - C++ signature: `void _0x21BDB85D84375015(int p0, BOOL p1)`
#[doc(alias = "_0x21BDB85D84375015")]
#[doc(alias = "N_0x21BDB85D84375015")]
#[inline]
pub fn _0x21bdb85d84375015(p0: i32, p1: bool) {
    invoke(0x21BDB85D84375015, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x2241C9B6F0DCF21F` — Native ID `0x2241C9B6F0DCF21F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2241C9B6F0DCF21F`
/// - C++ signature: `BOOL _0x2241C9B6F0DCF21F(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x2241C9B6F0DCF21F")]
#[doc(alias = "N_0x2241C9B6F0DCF21F")]
#[inline]
pub fn _0x2241c9b6f0dcf21f(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0x2241C9B6F0DCF21F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x279EBA5C6B88DD2F` — Native ID `0x279EBA5C6B88DD2F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x279EBA5C6B88DD2F`
/// - C++ signature: `BOOL _0x279EBA5C6B88DD2F(int p0, Any p1, int p2)`
#[doc(alias = "_0x279EBA5C6B88DD2F")]
#[doc(alias = "N_0x279EBA5C6B88DD2F")]
#[inline]
pub fn _0x279eba5c6b88dd2f(p0: i32, p1: Any, p2: i32) -> bool {
    invoke(0x279EBA5C6B88DD2F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x285428D440A82814` — Native ID `0x285428D440A82814` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x285428D440A82814`
/// - C++ signature: `int _0x285428D440A82814(int p0, Hash p1)`
#[doc(alias = "_0x285428D440A82814")]
#[doc(alias = "N_0x285428D440A82814")]
#[inline]
pub fn _0x285428d440a82814(p0: i32, p1: Hash) -> i32 {
    invoke(0x285428D440A82814, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x297621194AA4E314` — Native ID `0x297621194AA4E314` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x297621194AA4E314`
/// - C++ signature: `void _0x297621194AA4E314(int p0)`
#[doc(alias = "_0x297621194AA4E314")]
#[doc(alias = "N_0x297621194AA4E314")]
#[inline]
pub fn _0x297621194aa4e314(p0: i32) {
    invoke(0x297621194AA4E314, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x2CCF466CEB1A1080` — Native ID `0x2CCF466CEB1A1080` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2CCF466CEB1A1080`
/// - C++ signature: `BOOL _0x2CCF466CEB1A1080(int p0, BOOL p1)`
#[doc(alias = "_0x2CCF466CEB1A1080")]
#[doc(alias = "N_0x2CCF466CEB1A1080")]
#[inline]
pub fn _0x2ccf466ceb1a1080(p0: i32, p1: bool) -> bool {
    invoke(0x2CCF466CEB1A1080, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x2E89A454BD6A8373` — Native ID `0x2E89A454BD6A8373` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2E89A454BD6A8373`
/// - C++ signature: `int _0x2E89A454BD6A8373(Any p0, Any p1, Any p2, Any p3, Any p4, BOOL p5, BOOL p6)`
#[doc(alias = "_0x2E89A454BD6A8373")]
#[doc(alias = "N_0x2E89A454BD6A8373")]
#[inline]
pub fn _0x2e89a454bd6a8373(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: bool, p6: bool) -> i32 {
    invoke(0x2E89A454BD6A8373, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `MISC::_0x336FF3B161B9577A` — Native ID `0x336FF3B161B9577A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x336FF3B161B9577A`
/// - C++ signature: `int _0x336FF3B161B9577A(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x336FF3B161B9577A")]
#[doc(alias = "N_0x336FF3B161B9577A")]
#[inline]
pub fn _0x336ff3b161b9577a(p0: Entity, p1: i32, p2: bool) -> i32 {
    invoke(0x336FF3B161B9577A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x38363B4EA1F48A64` — Native ID `0x38363B4EA1F48A64` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x38363B4EA1F48A64`
/// - C++ signature: `Any _0x38363B4EA1F48A64()`
#[doc(alias = "_0x38363B4EA1F48A64")]
#[doc(alias = "N_0x38363B4EA1F48A64")]
#[inline]
pub fn _0x38363b4ea1f48a64() -> Any {
    invoke(0x38363B4EA1F48A64, |_| {})
}

/// `MISC::_0x3E3C457F9E0D201B` — Native ID `0x3E3C457F9E0D201B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3E3C457F9E0D201B`
/// - C++ signature: `BOOL _0x3E3C457F9E0D201B(int p0, int p1, Any p2)`
#[doc(alias = "_0x3E3C457F9E0D201B")]
#[doc(alias = "N_0x3E3C457F9E0D201B")]
#[inline]
pub fn _0x3e3c457f9e0d201b(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x3E3C457F9E0D201B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x40221393C9671267` — Native ID `0x40221393C9671267` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x40221393C9671267`
/// - C++ signature: `BOOL _0x40221393C9671267()`
#[doc(alias = "_0x40221393C9671267")]
#[doc(alias = "N_0x40221393C9671267")]
#[inline]
pub fn _0x40221393c9671267() -> bool {
    invoke(0x40221393C9671267, |_| {})
}

/// `MISC::_0x428C3B6501DBFE54` — Native ID `0x428C3B6501DBFE54` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x428C3B6501DBFE54`
/// - C++ signature: `int _0x428C3B6501DBFE54(int p0)`
#[doc(alias = "_0x428C3B6501DBFE54")]
#[doc(alias = "N_0x428C3B6501DBFE54")]
#[inline]
pub fn _0x428c3b6501dbfe54(p0: i32) -> i32 {
    invoke(0x428C3B6501DBFE54, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x43D99B6876AB6B17` — Native ID `0x43D99B6876AB6B17` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x43D99B6876AB6B17`
/// - C++ signature: `BOOL _0x43D99B6876AB6B17(Entity p0)`
#[doc(alias = "_0x43D99B6876AB6B17")]
#[doc(alias = "N_0x43D99B6876AB6B17")]
#[inline]
pub fn _0x43d99b6876ab6b17(p0: Entity) -> bool {
    invoke(0x43D99B6876AB6B17, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x445E49C55E96BD9E` — Native ID `0x445E49C55E96BD9E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x445E49C55E96BD9E`
/// - C++ signature: `BOOL _0x445E49C55E96BD9E(int p0, Any p1, Entity p2, int p3)`
#[doc(alias = "_0x445E49C55E96BD9E")]
#[doc(alias = "N_0x445E49C55E96BD9E")]
#[inline]
pub fn _0x445e49c55e96bd9e(p0: i32, p1: Any, p2: Entity, p3: i32) -> bool {
    invoke(0x445E49C55E96BD9E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MISC::_0x5071F60BB354A77E` — Native ID `0x5071F60BB354A77E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5071F60BB354A77E`
/// - C++ signature: `float _0x5071F60BB354A77E(int p0, BOOL p1)`
#[doc(alias = "_0x5071F60BB354A77E")]
#[doc(alias = "N_0x5071F60BB354A77E")]
#[inline]
pub fn _0x5071f60bb354a77e(p0: i32, p1: bool) -> f32 {
    invoke(0x5071F60BB354A77E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x51BF6DDF6E7237B1` — Native ID `0x51BF6DDF6E7237B1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x51BF6DDF6E7237B1`
/// - C++ signature: `int _0x51BF6DDF6E7237B1(int p0)`
#[doc(alias = "_0x51BF6DDF6E7237B1")]
#[doc(alias = "N_0x51BF6DDF6E7237B1")]
#[inline]
pub fn _0x51bf6ddf6e7237b1(p0: i32) -> i32 {
    invoke(0x51BF6DDF6E7237B1, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x53E6F24E5FE3AEE7` — Native ID `0x53E6F24E5FE3AEE7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x53E6F24E5FE3AEE7`
/// - C++ signature: `BOOL _0x53E6F24E5FE3AEE7(int p0)`
#[doc(alias = "_0x53E6F24E5FE3AEE7")]
#[doc(alias = "N_0x53E6F24E5FE3AEE7")]
#[inline]
pub fn _0x53e6f24e5fe3aee7(p0: i32) -> bool {
    invoke(0x53E6F24E5FE3AEE7, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x549A950E5103428F` — Native ID `0x549A950E5103428F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x549A950E5103428F`
/// - C++ signature: `float _0x549A950E5103428F(float p0)`
#[doc(alias = "_0x549A950E5103428F")]
#[doc(alias = "N_0x549A950E5103428F")]
#[inline]
pub fn _0x549a950e5103428f(p0: f32) -> f32 {
    invoke(0x549A950E5103428F, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x55DF89ED587EA8DF` — Native ID `0x55DF89ED587EA8DF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x55DF89ED587EA8DF`
/// - C++ signature: `int _0x55DF89ED587EA8DF(Vector3 p0, float p1)`
#[doc(alias = "_0x55DF89ED587EA8DF")]
#[doc(alias = "N_0x55DF89ED587EA8DF")]
#[inline]
pub fn _0x55df89ed587ea8df(p0: Vector3, p1: f32) -> i32 {
    invoke(0x55DF89ED587EA8DF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x5B18E7A46F12F62E` — Native ID `0x5B18E7A46F12F62E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5B18E7A46F12F62E`
/// - C++ signature: `Any _0x5B18E7A46F12F62E(int p0)`
#[doc(alias = "_0x5B18E7A46F12F62E")]
#[doc(alias = "N_0x5B18E7A46F12F62E")]
#[inline]
pub fn _0x5b18e7a46f12f62e(p0: i32) -> Any {
    invoke(0x5B18E7A46F12F62E, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x5DEA1F1A979DE4FB` — Native ID `0x5DEA1F1A979DE4FB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5DEA1F1A979DE4FB`
/// - C++ signature: `void _0x5DEA1F1A979DE4FB(int p0, int p1, int p2)`
#[doc(alias = "_0x5DEA1F1A979DE4FB")]
#[doc(alias = "N_0x5DEA1F1A979DE4FB")]
#[inline]
pub fn _0x5dea1f1a979de4fb(p0: i32, p1: i32, p2: i32) {
    invoke(0x5DEA1F1A979DE4FB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x670513015E5CCC78` — Native ID `0x670513015E5CCC78` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x670513015E5CCC78`
/// - C++ signature: `void _0x670513015E5CCC78(float p0)`
#[doc(alias = "_0x670513015E5CCC78")]
#[doc(alias = "N_0x670513015E5CCC78")]
#[inline]
pub fn _0x670513015e5ccc78(p0: f32) {
    invoke(0x670513015E5CCC78, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x69AA41189543AF68` — Native ID `0x69AA41189543AF68` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x69AA41189543AF68`
/// - C++ signature: `void _0x69AA41189543AF68(Entity p0, Any p1, BOOL p2)`
#[doc(alias = "_0x69AA41189543AF68")]
#[doc(alias = "N_0x69AA41189543AF68")]
#[inline]
pub fn _0x69aa41189543af68(p0: Entity, p1: Any, p2: bool) {
    invoke(0x69AA41189543AF68, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x6B56EBD5447CE98C` — Native ID `0x6B56EBD5447CE98C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6B56EBD5447CE98C`
/// - C++ signature: `int _0x6B56EBD5447CE98C(int p0)`
#[doc(alias = "_0x6B56EBD5447CE98C")]
#[doc(alias = "N_0x6B56EBD5447CE98C")]
#[inline]
pub fn _0x6b56ebd5447ce98c(p0: i32) -> i32 {
    invoke(0x6B56EBD5447CE98C, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x6C2973E1EC132C3D` — Native ID `0x6C2973E1EC132C3D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6C2973E1EC132C3D`
/// - C++ signature: `int _0x6C2973E1EC132C3D(int p0, float p1, float p2, float p3, Any p4)`
#[doc(alias = "_0x6C2973E1EC132C3D")]
#[doc(alias = "N_0x6C2973E1EC132C3D")]
#[inline]
pub fn _0x6c2973e1ec132c3d(p0: i32, p1: f32, p2: f32, p3: f32, p4: Any) -> i32 {
    invoke(0x6C2973E1EC132C3D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `MISC::_0x6CD3654A4EA32D06` — Native ID `0x6CD3654A4EA32D06` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6CD3654A4EA32D06`
/// - C++ signature: `Hash _0x6CD3654A4EA32D06(Entity p0)`
#[doc(alias = "_0x6CD3654A4EA32D06")]
#[doc(alias = "N_0x6CD3654A4EA32D06")]
#[inline]
pub fn _0x6cd3654a4ea32d06(p0: Entity) -> Hash {
    invoke(0x6CD3654A4EA32D06, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x6EB039853E3CE8B9` — Native ID `0x6EB039853E3CE8B9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6EB039853E3CE8B9`
/// - C++ signature: `void _0x6EB039853E3CE8B9(int p0, int p1)`
#[doc(alias = "_0x6EB039853E3CE8B9")]
#[doc(alias = "N_0x6EB039853E3CE8B9")]
#[inline]
pub fn _0x6eb039853e3ce8b9(p0: i32, p1: i32) {
    invoke(0x6EB039853E3CE8B9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x702229C7017811F7` — Native ID `0x702229C7017811F7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x702229C7017811F7`
/// - C++ signature: `BOOL _0x702229C7017811F7(int p0, Any p1)`
#[doc(alias = "_0x702229C7017811F7")]
#[doc(alias = "N_0x702229C7017811F7")]
#[inline]
pub fn _0x702229c7017811f7(p0: i32, p1: Any) -> bool {
    invoke(0x702229C7017811F7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x720E1FEEB8C2F549` — Native ID `0x720E1FEEB8C2F549` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x720E1FEEB8C2F549`
/// - C++ signature: `BOOL _0x720E1FEEB8C2F549()`
#[doc(alias = "_0x720E1FEEB8C2F549")]
#[doc(alias = "N_0x720E1FEEB8C2F549")]
#[inline]
pub fn _0x720e1feeb8c2f549() -> bool {
    invoke(0x720E1FEEB8C2F549, |_| {})
}

/// `MISC::_0x765C023CFD68C8C9` — Native ID `0x765C023CFD68C8C9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x765C023CFD68C8C9`
/// - C++ signature: `BOOL _0x765C023CFD68C8C9(int p0, BOOL p1)`
#[doc(alias = "_0x765C023CFD68C8C9")]
#[doc(alias = "N_0x765C023CFD68C8C9")]
#[inline]
pub fn _0x765c023cfd68c8c9(p0: i32, p1: bool) -> bool {
    invoke(0x765C023CFD68C8C9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x767DF28F7ACBEBBB` — Native ID `0x767DF28F7ACBEBBB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x767DF28F7ACBEBBB`
/// - C++ signature: `Hash _0x767DF28F7ACBEBBB(int p0, int p1, int p2)`
#[doc(alias = "_0x767DF28F7ACBEBBB")]
#[doc(alias = "N_0x767DF28F7ACBEBBB")]
#[inline]
pub fn _0x767df28f7acbebbb(p0: i32, p1: i32, p2: i32) -> Hash {
    invoke(0x767DF28F7ACBEBBB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x7753CBBD1F06EB8C` — Native ID `0x7753CBBD1F06EB8C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7753CBBD1F06EB8C`
/// - C++ signature: `BOOL _0x7753CBBD1F06EB8C(int p0, Hash p1, BOOL p2)`
#[doc(alias = "_0x7753CBBD1F06EB8C")]
#[doc(alias = "N_0x7753CBBD1F06EB8C")]
#[inline]
pub fn _0x7753cbbd1f06eb8c(p0: i32, p1: Hash, p2: bool) -> bool {
    invoke(0x7753CBBD1F06EB8C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x7E79460914D3E425` — Native ID `0x7E79460914D3E425` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7E79460914D3E425`
/// - C++ signature: `int _0x7E79460914D3E425(Any p0)`
#[doc(alias = "_0x7E79460914D3E425")]
#[doc(alias = "N_0x7E79460914D3E425")]
#[inline]
pub fn _0x7e79460914d3e425(p0: Any) -> i32 {
    invoke(0x7E79460914D3E425, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x7F8ADB0301DBABC2` — Native ID `0x7F8ADB0301DBABC2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7F8ADB0301DBABC2`
/// - C++ signature: `BOOL _0x7F8ADB0301DBABC2(int p0, int p1, Any p2)`
#[doc(alias = "_0x7F8ADB0301DBABC2")]
#[doc(alias = "N_0x7F8ADB0301DBABC2")]
#[inline]
pub fn _0x7f8adb0301dbabc2(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x7F8ADB0301DBABC2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x81699B9B6375D40C` — Native ID `0x81699B9B6375D40C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x81699B9B6375D40C`
/// - C++ signature: `void _0x81699B9B6375D40C(Entity p0, int p1)`
#[doc(alias = "_0x81699B9B6375D40C")]
#[doc(alias = "N_0x81699B9B6375D40C")]
#[inline]
pub fn _0x81699b9b6375d40c(p0: Entity, p1: i32) {
    invoke(0x81699B9B6375D40C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x83959D5574D7F0BE` — Native ID `0x83959D5574D7F0BE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x83959D5574D7F0BE`
/// - C++ signature: `void _0x83959D5574D7F0BE(int p0, BOOL p1)`
#[doc(alias = "_0x83959D5574D7F0BE")]
#[doc(alias = "N_0x83959D5574D7F0BE")]
#[inline]
pub fn _0x83959d5574d7f0be(p0: i32, p1: bool) {
    invoke(0x83959D5574D7F0BE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x8456A4A63BF91AF7` — Native ID `0x8456A4A63BF91AF7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8456A4A63BF91AF7`
/// - C++ signature: `Hash _0x8456A4A63BF91AF7(int p0, int p1, Any p2)`
#[doc(alias = "_0x8456A4A63BF91AF7")]
#[doc(alias = "N_0x8456A4A63BF91AF7")]
#[inline]
pub fn _0x8456a4a63bf91af7(p0: i32, p1: i32, p2: Any) -> Hash {
    invoke(0x8456A4A63BF91AF7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0x8575899695989DB0` — Native ID `0x8575899695989DB0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8575899695989DB0`
/// - C++ signature: `Hash _0x8575899695989DB0(int p0, Any p1)`
#[doc(alias = "_0x8575899695989DB0")]
#[doc(alias = "N_0x8575899695989DB0")]
#[inline]
pub fn _0x8575899695989db0(p0: i32, p1: Any) -> Hash {
    invoke(0x8575899695989DB0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x8633229BB9084E2F` — Native ID `0x8633229BB9084E2F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8633229BB9084E2F`
/// - C++ signature: `BOOL _0x8633229BB9084E2F()`
#[doc(alias = "_0x8633229BB9084E2F")]
#[doc(alias = "N_0x8633229BB9084E2F")]
#[inline]
pub fn _0x8633229bb9084e2f() -> bool {
    invoke(0x8633229BB9084E2F, |_| {})
}

/// `MISC::_0x8A7A172421D89484` — Native ID `0x8A7A172421D89484` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8A7A172421D89484`
/// - C++ signature: `Any _0x8A7A172421D89484(int p0, int p1)`
#[doc(alias = "_0x8A7A172421D89484")]
#[doc(alias = "N_0x8A7A172421D89484")]
#[inline]
pub fn _0x8a7a172421d89484(p0: i32, p1: i32) -> Any {
    invoke(0x8A7A172421D89484, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x8BAC713CC3A0E4B8` — Native ID `0x8BAC713CC3A0E4B8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8BAC713CC3A0E4B8`
/// - C++ signature: `Hash _0x8BAC713CC3A0E4B8(int p0, int p1)`
#[doc(alias = "_0x8BAC713CC3A0E4B8")]
#[doc(alias = "N_0x8BAC713CC3A0E4B8")]
#[inline]
pub fn _0x8bac713cc3a0e4b8(p0: i32, p1: i32) -> Hash {
    invoke(0x8BAC713CC3A0E4B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x953E3D745EBD5F97` — Native ID `0x953E3D745EBD5F97` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x953E3D745EBD5F97`
/// - C++ signature: `Any _0x953E3D745EBD5F97(Any p0)`
#[doc(alias = "_0x953E3D745EBD5F97")]
#[doc(alias = "N_0x953E3D745EBD5F97")]
#[inline]
pub fn _0x953e3d745ebd5f97(p0: Any) -> Any {
    invoke(0x953E3D745EBD5F97, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0x95870E1A0ED5FA36` — Native ID `0x95870E1A0ED5FA36` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x95870E1A0ED5FA36`
/// - C++ signature: `BOOL _0x95870E1A0ED5FA36()`
#[doc(alias = "_0x95870E1A0ED5FA36")]
#[doc(alias = "N_0x95870E1A0ED5FA36")]
#[inline]
pub fn _0x95870e1a0ed5fa36() -> bool {
    invoke(0x95870E1A0ED5FA36, |_| {})
}

/// `MISC::_0x9E1672BF38BA217A` — Native ID `0x9E1672BF38BA217A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9E1672BF38BA217A`
/// - C++ signature: `void _0x9E1672BF38BA217A(int p0, int p1)`
#[doc(alias = "_0x9E1672BF38BA217A")]
#[doc(alias = "N_0x9E1672BF38BA217A")]
#[inline]
pub fn _0x9e1672bf38ba217a(p0: i32, p1: i32) {
    invoke(0x9E1672BF38BA217A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0x9FB536C1F4096ED3` — Native ID `0x9FB536C1F4096ED3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9FB536C1F4096ED3`
/// - C++ signature: `int _0x9FB536C1F4096ED3(int p0, int p1, Any p2)`
#[doc(alias = "_0x9FB536C1F4096ED3")]
#[doc(alias = "N_0x9FB536C1F4096ED3")]
#[inline]
pub fn _0x9fb536c1f4096ed3(p0: i32, p1: i32, p2: Any) -> i32 {
    invoke(0x9FB536C1F4096ED3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0xA117AF47CF2C2E11` — Native ID `0xA117AF47CF2C2E11` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA117AF47CF2C2E11`
/// - C++ signature: `void _0xA117AF47CF2C2E11()`
#[doc(alias = "_0xA117AF47CF2C2E11")]
#[doc(alias = "N_0xA117AF47CF2C2E11")]
#[inline]
pub fn _0xa117af47cf2c2e11() {
    invoke(0xA117AF47CF2C2E11, |_| {})
}

/// `MISC::_0xA1A61CD4B04C12D2` — Native ID `0xA1A61CD4B04C12D2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA1A61CD4B04C12D2`
/// - C++ signature: `int _0xA1A61CD4B04C12D2(int p0)`
#[doc(alias = "_0xA1A61CD4B04C12D2")]
#[doc(alias = "N_0xA1A61CD4B04C12D2")]
#[inline]
pub fn _0xa1a61cd4b04c12d2(p0: i32) -> i32 {
    invoke(0xA1A61CD4B04C12D2, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xA1AFF1EBFAAD1345` — Native ID `0xA1AFF1EBFAAD1345` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA1AFF1EBFAAD1345`
/// - C++ signature: `void _0xA1AFF1EBFAAD1345(int p0, int p1)`
#[doc(alias = "_0xA1AFF1EBFAAD1345")]
#[doc(alias = "N_0xA1AFF1EBFAAD1345")]
#[inline]
pub fn _0xa1aff1ebfaad1345(p0: i32, p1: i32) {
    invoke(0xA1AFF1EBFAAD1345, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xA830EBBC8EF3BBB2` — Native ID `0xA830EBBC8EF3BBB2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA830EBBC8EF3BBB2`
/// - C++ signature: `int _0xA830EBBC8EF3BBB2()`
#[doc(alias = "_0xA830EBBC8EF3BBB2")]
#[doc(alias = "N_0xA830EBBC8EF3BBB2")]
#[inline]
pub fn _0xa830ebbc8ef3bbb2() -> i32 {
    invoke(0xA830EBBC8EF3BBB2, |_| {})
}

/// `MISC::_0xABA6395F01117A29` — Native ID `0xABA6395F01117A29` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xABA6395F01117A29`
/// - C++ signature: `int _0xABA6395F01117A29(int p0, int p1)`
#[doc(alias = "_0xABA6395F01117A29")]
#[doc(alias = "N_0xABA6395F01117A29")]
#[inline]
pub fn _0xaba6395f01117a29(p0: i32, p1: i32) -> i32 {
    invoke(0xABA6395F01117A29, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xAD8AF72A3A7F5A90` — Native ID `0xAD8AF72A3A7F5A90` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAD8AF72A3A7F5A90`
/// - C++ signature: `void _0xAD8AF72A3A7F5A90(int p0)`
#[doc(alias = "_0xAD8AF72A3A7F5A90")]
#[doc(alias = "N_0xAD8AF72A3A7F5A90")]
#[inline]
pub fn _0xad8af72a3a7f5a90(p0: i32) {
    invoke(0xAD8AF72A3A7F5A90, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xAFA09F8BEEEE7FB7` — Native ID `0xAFA09F8BEEEE7FB7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAFA09F8BEEEE7FB7`
/// - C++ signature: `Entity _0xAFA09F8BEEEE7FB7(int p0)`
#[doc(alias = "_0xAFA09F8BEEEE7FB7")]
#[doc(alias = "N_0xAFA09F8BEEEE7FB7")]
#[inline]
pub fn _0xafa09f8beeee7fb7(p0: i32) -> Entity {
    invoke(0xAFA09F8BEEEE7FB7, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xB26F723EC6E0F618` — Native ID `0xB26F723EC6E0F618` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB26F723EC6E0F618`
/// - C++ signature: `int _0xB26F723EC6E0F618(int p0)`
#[doc(alias = "_0xB26F723EC6E0F618")]
#[doc(alias = "N_0xB26F723EC6E0F618")]
#[inline]
pub fn _0xb26f723ec6e0f618(p0: i32) -> i32 {
    invoke(0xB26F723EC6E0F618, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xB271E5BC174BBA1F` — Native ID `0xB271E5BC174BBA1F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB271E5BC174BBA1F`
/// - C++ signature: `void _0xB271E5BC174BBA1F(Hash p0, float p1, float p2)`
#[doc(alias = "_0xB271E5BC174BBA1F")]
#[doc(alias = "N_0xB271E5BC174BBA1F")]
#[inline]
pub fn _0xb271e5bc174bba1f(p0: Hash, p1: f32, p2: f32) {
    invoke(0xB271E5BC174BBA1F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0xB6A912351184D06A` — Native ID `0xB6A912351184D06A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB6A912351184D06A`
/// - C++ signature: `BOOL _0xB6A912351184D06A(Hash p0, Any p1, Any p2, Any p3)`
#[doc(alias = "_0xB6A912351184D06A")]
#[doc(alias = "N_0xB6A912351184D06A")]
#[inline]
pub fn _0xb6a912351184d06a(p0: Hash, p1: Any, p2: Any, p3: Any) -> bool {
    invoke(0xB6A912351184D06A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MISC::_0xB6D3463D3684A7C8` — Native ID `0xB6D3463D3684A7C8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB6D3463D3684A7C8`
/// - C++ signature: `void _0xB6D3463D3684A7C8(Entity p0, BOOL p1)`
#[doc(alias = "_0xB6D3463D3684A7C8")]
#[doc(alias = "N_0xB6D3463D3684A7C8")]
#[inline]
pub fn _0xb6d3463d3684a7c8(p0: Entity, p1: bool) {
    invoke(0xB6D3463D3684A7C8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xB89BD7319094ADD8` — Native ID `0xB89BD7319094ADD8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB89BD7319094ADD8`
/// - C++ signature: `Any _0xB89BD7319094ADD8(Any p0)`
#[doc(alias = "_0xB89BD7319094ADD8")]
#[doc(alias = "N_0xB89BD7319094ADD8")]
#[inline]
pub fn _0xb89bd7319094add8(p0: Any) -> Any {
    invoke(0xB89BD7319094ADD8, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xB92F90AC7F21B6AD` — Native ID `0xB92F90AC7F21B6AD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB92F90AC7F21B6AD`
/// - C++ signature: `Hash _0xB92F90AC7F21B6AD(int p0, int p1)`
#[doc(alias = "_0xB92F90AC7F21B6AD")]
#[doc(alias = "N_0xB92F90AC7F21B6AD")]
#[inline]
pub fn _0xb92f90ac7f21b6ad(p0: i32, p1: i32) -> Hash {
    invoke(0xB92F90AC7F21B6AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xB95D6C052D41C9D1` — Native ID `0xB95D6C052D41C9D1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB95D6C052D41C9D1`
/// - C++ signature: `void _0xB95D6C052D41C9D1(float p0)`
#[doc(alias = "_0xB95D6C052D41C9D1")]
#[doc(alias = "N_0xB95D6C052D41C9D1")]
#[inline]
pub fn _0xb95d6c052d41c9d1(p0: f32) {
    invoke(0xB95D6C052D41C9D1, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xBD9503EBA72EEA97` — Native ID `0xBD9503EBA72EEA97` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBD9503EBA72EEA97`
/// - C++ signature: `Entity _0xBD9503EBA72EEA97(int p0)`
#[doc(alias = "_0xBD9503EBA72EEA97")]
#[doc(alias = "N_0xBD9503EBA72EEA97")]
#[inline]
pub fn _0xbd9503eba72eea97(p0: i32) -> Entity {
    invoke(0xBD9503EBA72EEA97, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xBD98CF676638B3A1` — Native ID `0xBD98CF676638B3A1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBD98CF676638B3A1`
/// - C++ signature: `void _0xBD98CF676638B3A1(BOOL p0)`
#[doc(alias = "_0xBD98CF676638B3A1")]
#[doc(alias = "N_0xBD98CF676638B3A1")]
#[inline]
pub fn _0xbd98cf676638b3a1(p0: bool) {
    invoke(0xBD98CF676638B3A1, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xC2F0F59F0FE34DE2` — Native ID `0xC2F0F59F0FE34DE2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC2F0F59F0FE34DE2`
/// - C++ signature: `void _0xC2F0F59F0FE34DE2(int p0, BOOL p1)`
#[doc(alias = "_0xC2F0F59F0FE34DE2")]
#[doc(alias = "N_0xC2F0F59F0FE34DE2")]
#[inline]
pub fn _0xc2f0f59f0fe34de2(p0: i32, p1: bool) {
    invoke(0xC2F0F59F0FE34DE2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xC359E06DA2A87B62` — Native ID `0xC359E06DA2A87B62` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC359E06DA2A87B62`
/// - C++ signature: `void _0xC359E06DA2A87B62(int p0, int p1)`
#[doc(alias = "_0xC359E06DA2A87B62")]
#[doc(alias = "N_0xC359E06DA2A87B62")]
#[inline]
pub fn _0xc359e06da2a87b62(p0: i32, p1: i32) {
    invoke(0xC359E06DA2A87B62, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xC5DCDCD7FA57F0DE` — Native ID `0xC5DCDCD7FA57F0DE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC5DCDCD7FA57F0DE`
/// - C++ signature: `Hash _0xC5DCDCD7FA57F0DE(Entity p0)`
#[doc(alias = "_0xC5DCDCD7FA57F0DE")]
#[doc(alias = "N_0xC5DCDCD7FA57F0DE")]
#[inline]
pub fn _0xc5dcdcd7fa57f0de(p0: Entity) -> Hash {
    invoke(0xC5DCDCD7FA57F0DE, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xC876053467457493` — Native ID `0xC876053467457493` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC876053467457493`
/// - C++ signature: `int _0xC876053467457493(Entity p0)`
#[doc(alias = "_0xC876053467457493")]
#[doc(alias = "N_0xC876053467457493")]
#[inline]
pub fn _0xc876053467457493(p0: Entity) -> i32 {
    invoke(0xC876053467457493, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xCFAA3941C99C273E` — Native ID `0xCFAA3941C99C273E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCFAA3941C99C273E`
/// - C++ signature: `int _0xCFAA3941C99C273E(Any p0)`
#[doc(alias = "_0xCFAA3941C99C273E")]
#[doc(alias = "N_0xCFAA3941C99C273E")]
#[inline]
pub fn _0xcfaa3941c99c273e(p0: Any) -> i32 {
    invoke(0xCFAA3941C99C273E, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xD3772573BB676DDD` — Native ID `0xD3772573BB676DDD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD3772573BB676DDD`
/// - C++ signature: `float _0xD3772573BB676DDD(int p0)`
#[doc(alias = "_0xD3772573BB676DDD")]
#[doc(alias = "N_0xD3772573BB676DDD")]
#[inline]
pub fn _0xd3772573bb676ddd(p0: i32) -> f32 {
    invoke(0xD3772573BB676DDD, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xD4FA814DA5711897` — Native ID `0xD4FA814DA5711897` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD4FA814DA5711897`
/// - C++ signature: `int _0xD4FA814DA5711897()`
#[doc(alias = "_0xD4FA814DA5711897")]
#[doc(alias = "N_0xD4FA814DA5711897")]
#[inline]
pub fn _0xd4fa814da5711897() -> i32 {
    invoke(0xD4FA814DA5711897, |_| {})
}

/// `MISC::_0xD542F43AAF6245E2` — Native ID `0xD542F43AAF6245E2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD542F43AAF6245E2`
/// - C++ signature: `BOOL _0xD542F43AAF6245E2(int p0, int p1, Any p2)`
#[doc(alias = "_0xD542F43AAF6245E2")]
#[doc(alias = "N_0xD542F43AAF6245E2")]
#[inline]
pub fn _0xd542f43aaf6245e2(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0xD542F43AAF6245E2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0xD5D7B19505934E00` — Native ID `0xD5D7B19505934E00` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD5D7B19505934E00`
/// - C++ signature: `void _0xD5D7B19505934E00()`
#[doc(alias = "_0xD5D7B19505934E00")]
#[doc(alias = "N_0xD5D7B19505934E00")]
#[inline]
pub fn _0xd5d7b19505934e00() {
    invoke(0xD5D7B19505934E00, |_| {})
}

/// `MISC::_0xD68498E65D4DEE16` — Native ID `0xD68498E65D4DEE16` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD68498E65D4DEE16`
/// - C++ signature: `void _0xD68498E65D4DEE16(BOOL p0)`
#[doc(alias = "_0xD68498E65D4DEE16")]
#[doc(alias = "N_0xD68498E65D4DEE16")]
#[inline]
pub fn _0xd68498e65d4dee16(p0: bool) {
    invoke(0xD68498E65D4DEE16, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xD7387DCE9FF752DA` — Native ID `0xD7387DCE9FF752DA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD7387DCE9FF752DA`
/// - C++ signature: `void _0xD7387DCE9FF752DA(Any p0, Any p1, BOOL p2)`
#[doc(alias = "_0xD7387DCE9FF752DA")]
#[doc(alias = "N_0xD7387DCE9FF752DA")]
#[inline]
pub fn _0xd7387dce9ff752da(p0: Any, p1: Any, p2: bool) {
    invoke(0xD7387DCE9FF752DA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0xD83248EA117A958C` — Native ID `0xD83248EA117A958C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD83248EA117A958C`
/// - C++ signature: `void _0xD83248EA117A958C(int p0)`
#[doc(alias = "_0xD83248EA117A958C")]
#[doc(alias = "N_0xD83248EA117A958C")]
#[inline]
pub fn _0xd83248ea117a958c(p0: i32) {
    invoke(0xD83248EA117A958C, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xD8FB6FBC27A4DA76` — Native ID `0xD8FB6FBC27A4DA76` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD8FB6FBC27A4DA76`
/// - C++ signature: `int _0xD8FB6FBC27A4DA76(int p0, int p1)`
#[doc(alias = "_0xD8FB6FBC27A4DA76")]
#[doc(alias = "N_0xD8FB6FBC27A4DA76")]
#[inline]
pub fn _0xd8fb6fbc27a4da76(p0: i32, p1: i32) -> i32 {
    invoke(0xD8FB6FBC27A4DA76, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xD92913E9176047D0` — Native ID `0xD92913E9176047D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD92913E9176047D0`
/// - C++ signature: `void _0xD92913E9176047D0(int p0, BOOL p1)`
#[doc(alias = "_0xD92913E9176047D0")]
#[doc(alias = "N_0xD92913E9176047D0")]
#[inline]
pub fn _0xd92913e9176047d0(p0: i32, p1: bool) {
    invoke(0xD92913E9176047D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xDBF781FADEF18E60` — Native ID `0xDBF781FADEF18E60` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDBF781FADEF18E60`
/// - C++ signature: `float _0xDBF781FADEF18E60()`
#[doc(alias = "_0xDBF781FADEF18E60")]
#[doc(alias = "N_0xDBF781FADEF18E60")]
#[inline]
pub fn _0xdbf781fadef18e60() -> f32 {
    invoke(0xDBF781FADEF18E60, |_| {})
}

/// `MISC::_0xDDDB538E4C474272` — Native ID `0xDDDB538E4C474272` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDDDB538E4C474272`
/// - C++ signature: `BOOL _0xDDDB538E4C474272()`
#[doc(alias = "_0xDDDB538E4C474272")]
#[doc(alias = "N_0xDDDB538E4C474272")]
#[inline]
pub fn _0xdddb538e4c474272() -> bool {
    invoke(0xDDDB538E4C474272, |_| {})
}

/// `MISC::_0xDE3A98CC00C0AD3D` — Native ID `0xDE3A98CC00C0AD3D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDE3A98CC00C0AD3D`
/// - C++ signature: `void _0xDE3A98CC00C0AD3D(int p0, BOOL p1)`
#[doc(alias = "_0xDE3A98CC00C0AD3D")]
#[doc(alias = "N_0xDE3A98CC00C0AD3D")]
#[inline]
pub fn _0xde3a98cc00c0ad3d(p0: i32, p1: bool) {
    invoke(0xDE3A98CC00C0AD3D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xDE5E897C76041647` — Native ID `0xDE5E897C76041647` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDE5E897C76041647`
/// - C++ signature: `void _0xDE5E897C76041647(Entity p0, BOOL p1)`
#[doc(alias = "_0xDE5E897C76041647")]
#[doc(alias = "N_0xDE5E897C76041647")]
#[inline]
pub fn _0xde5e897c76041647(p0: Entity, p1: bool) {
    invoke(0xDE5E897C76041647, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xE6F5EF355D60987E` — Native ID `0xE6F5EF355D60987E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE6F5EF355D60987E`
/// - C++ signature: `Any _0xE6F5EF355D60987E(Any p0)`
#[doc(alias = "_0xE6F5EF355D60987E")]
#[doc(alias = "N_0xE6F5EF355D60987E")]
#[inline]
pub fn _0xe6f5ef355d60987e(p0: Any) -> Any {
    invoke(0xE6F5EF355D60987E, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xE7622B4886266059` — Native ID `0xE7622B4886266059` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE7622B4886266059`
/// - C++ signature: `BOOL _0xE7622B4886266059(Any p0, Any p1, Any p2)`
#[doc(alias = "_0xE7622B4886266059")]
#[doc(alias = "N_0xE7622B4886266059")]
#[inline]
pub fn _0xe7622b4886266059(p0: Any, p1: Any, p2: Any) -> bool {
    invoke(0xE7622B4886266059, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0xE8D8030504D180D3` — Native ID `0xE8D8030504D180D3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE8D8030504D180D3`
/// - C++ signature: `BOOL _0xE8D8030504D180D3(int p0, Any p1, Entity p2, Any p3, Any p4, int p5)`
#[doc(alias = "_0xE8D8030504D180D3")]
#[doc(alias = "N_0xE8D8030504D180D3")]
#[inline]
pub fn _0xe8d8030504d180d3(p0: i32, p1: Any, p2: Entity, p3: Any, p4: Any, p5: i32) -> bool {
    invoke(0xE8D8030504D180D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `MISC::_0xE981890A1D04A3A6` — Native ID `0xE981890A1D04A3A6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE981890A1D04A3A6`
/// - C++ signature: `Any _0xE981890A1D04A3A6(int p0, int p1)`
#[doc(alias = "_0xE981890A1D04A3A6")]
#[doc(alias = "N_0xE981890A1D04A3A6")]
#[inline]
pub fn _0xe981890a1d04a3a6(p0: i32, p1: i32) -> Any {
    invoke(0xE981890A1D04A3A6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xE9A47BB4FEA07BFB` — Native ID `0xE9A47BB4FEA07BFB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE9A47BB4FEA07BFB`
/// - C++ signature: `void _0xE9A47BB4FEA07BFB(float p0)`
#[doc(alias = "_0xE9A47BB4FEA07BFB")]
#[doc(alias = "N_0xE9A47BB4FEA07BFB")]
#[inline]
pub fn _0xe9a47bb4fea07bfb(p0: f32) {
    invoke(0xE9A47BB4FEA07BFB, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xEC3033DE5262205E` — Native ID `0xEC3033DE5262205E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEC3033DE5262205E`
/// - C++ signature: `Any _0xEC3033DE5262205E(int p0)`
#[doc(alias = "_0xEC3033DE5262205E")]
#[doc(alias = "N_0xEC3033DE5262205E")]
#[inline]
pub fn _0xec3033de5262205e(p0: i32) -> Any {
    invoke(0xEC3033DE5262205E, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xF0906FD6CFF109C4` — Native ID `0xF0906FD6CFF109C4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF0906FD6CFF109C4`
/// - C++ signature: `void _0xF0906FD6CFF109C4(int p0)`
#[doc(alias = "_0xF0906FD6CFF109C4")]
#[doc(alias = "N_0xF0906FD6CFF109C4")]
#[inline]
pub fn _0xf0906fd6cff109c4(p0: i32) {
    invoke(0xF0906FD6CFF109C4, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xF1DA91BC5BD3E664` — Native ID `0xF1DA91BC5BD3E664` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF1DA91BC5BD3E664`
/// - C++ signature: `void _0xF1DA91BC5BD3E664(int p0, int p1, BOOL p2)`
#[doc(alias = "_0xF1DA91BC5BD3E664")]
#[doc(alias = "N_0xF1DA91BC5BD3E664")]
#[inline]
pub fn _0xf1da91bc5bd3e664(p0: i32, p1: i32, p2: bool) {
    invoke(0xF1DA91BC5BD3E664, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0xF33E27C8D1F03DC0` — Native ID `0xF33E27C8D1F03DC0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF33E27C8D1F03DC0`
/// - C++ signature: `void _0xF33E27C8D1F03DC0(int p0, int p1, int p2)`
#[doc(alias = "_0xF33E27C8D1F03DC0")]
#[doc(alias = "N_0xF33E27C8D1F03DC0")]
#[inline]
pub fn _0xf33e27c8d1f03dc0(p0: i32, p1: i32, p2: i32) {
    invoke(0xF33E27C8D1F03DC0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_0xF58B6C49DED21EFB` — Native ID `0xF58B6C49DED21EFB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF58B6C49DED21EFB`
/// - C++ signature: `BOOL _0xF58B6C49DED21EFB(int p0, Any p1)`
#[doc(alias = "_0xF58B6C49DED21EFB")]
#[doc(alias = "N_0xF58B6C49DED21EFB")]
#[inline]
pub fn _0xf58b6c49ded21efb(p0: i32, p1: Any) -> bool {
    invoke(0xF58B6C49DED21EFB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xF7A9FC33FE08B0FA` — Native ID `0xF7A9FC33FE08B0FA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF7A9FC33FE08B0FA`
/// - C++ signature: `void _0xF7A9FC33FE08B0FA(int p0, BOOL p1)`
#[doc(alias = "_0xF7A9FC33FE08B0FA")]
#[doc(alias = "N_0xF7A9FC33FE08B0FA")]
#[inline]
pub fn _0xf7a9fc33fe08b0fa(p0: i32, p1: bool) {
    invoke(0xF7A9FC33FE08B0FA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_0xFE58E801D3E689E1` — Native ID `0xFE58E801D3E689E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFE58E801D3E689E1`
/// - C++ signature: `Any _0xFE58E801D3E689E1(int p0)`
#[doc(alias = "_0xFE58E801D3E689E1")]
#[doc(alias = "N_0xFE58E801D3E689E1")]
#[inline]
pub fn _0xfe58e801d3e689e1(p0: i32) -> Any {
    invoke(0xFE58E801D3E689E1, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_0xFF6F18C5F9E9CDA0` — Native ID `0xFF6F18C5F9E9CDA0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFF6F18C5F9E9CDA0`
/// - C++ signature: `void _0xFF6F18C5F9E9CDA0(int p0)`
#[doc(alias = "_0xFF6F18C5F9E9CDA0")]
#[doc(alias = "N_0xFF6F18C5F9E9CDA0")]
#[inline]
pub fn _0xff6f18c5f9e9cda0(p0: i32) {
    invoke(0xFF6F18C5F9E9CDA0, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_ADD_DISPATCH_SPAWN_BLOCKING_AREA` — Native ID `0xF7BDEBD95D2A5D9D` (`guide`).
///
/// - FiveM Lua alias: `_AddDispatchSpawnBlockingArea`
/// - C++ signature: `int _ADD_DISPATCH_SPAWN_BLOCKING_AREA(int p0)`
#[doc(alias = "_ADD_DISPATCH_SPAWN_BLOCKING_AREA")]
#[doc(alias = "_AddDispatchSpawnBlockingArea")]
#[inline]
pub fn _add_dispatch_spawn_blocking_area(p0: i32) -> i32 {
    invoke(0xF7BDEBD95D2A5D9D, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_CLEAR_VOLUME_AREA` — Native ID `0xC681A377D032AD75` (`guide`).
///
/// - FiveM Lua alias: `_ClearVolumeArea`
/// - C++ signature: `void _CLEAR_VOLUME_AREA(int p0, int p1)`
#[doc(alias = "_CLEAR_VOLUME_AREA")]
#[doc(alias = "_ClearVolumeArea")]
#[inline]
pub fn _clear_volume_area(p0: i32, p1: i32) {
    invoke(0xC681A377D032AD75, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_DOES_ITEM_HAVE_VALID_BASE` — Native ID `0x36387E8742391C9B` (`guide`).
///
/// - FiveM Lua alias: `_DoesItemHaveValidBase`
/// - C++ signature: `BOOL _DOES_ITEM_HAVE_VALID_BASE(int p0)`
#[doc(alias = "_DOES_ITEM_HAVE_VALID_BASE")]
#[doc(alias = "_DoesItemHaveValidBase")]
#[inline]
pub fn _does_item_have_valid_base(p0: i32) -> bool {
    invoke(0x36387E8742391C9B, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_FORCE_LIGHTNING_FLASH_AT_COORDS` — Native ID `0x2E86A683986BCAC8` (`guide`).
///
/// - FiveM Lua alias: `_ForceLightningFlashAtCoords`
/// - C++ signature: `void _FORCE_LIGHTNING_FLASH_AT_COORDS(Vector3 p0)`
#[doc(alias = "_FORCE_LIGHTNING_FLASH_AT_COORDS")]
#[doc(alias = "_ForceLightningFlashAtCoords")]
#[inline]
pub fn _force_lightning_flash_at_coords(p0: Vector3) {
    invoke(0x2E86A683986BCAC8, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_GET_ENTITY_FROM_ITEM` — Native ID `0x2B1050F111FB3F50` (`guide`).
///
/// - FiveM Lua alias: `_GetEntityFromItem`
/// - C++ signature: `Entity _GET_ENTITY_FROM_ITEM(int p0)`
#[doc(alias = "_GET_ENTITY_FROM_ITEM")]
#[doc(alias = "_GetEntityFromItem")]
#[inline]
pub fn _get_entity_from_item(p0: i32) -> Entity {
    invoke(0x2B1050F111FB3F50, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_GET_FORCED_WEATHER` — Native ID `0x0A2C87B322A9F541` (`guide`).
///
/// - FiveM Lua alias: `_GetForcedWeather`
/// - C++ signature: `void _GET_FORCED_WEATHER(Any p0, Any p1)`
#[doc(alias = "_GET_FORCED_WEATHER")]
#[doc(alias = "_GetForcedWeather")]
#[inline]
pub fn _get_forced_weather(p0: Any, p1: Any) {
    invoke(0x0A2C87B322A9F541, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MISC::_GET_GAME_TIMER_NON_SCALED_CLIPPED` — Native ID `0xDEFC528DB7C473AB` (`guide`).
///
/// - FiveM Lua alias: `_GetGameTimerNonScaledClipped`
/// - C++ signature: `int _GET_GAME_TIMER_NON_SCALED_CLIPPED()`
#[doc(alias = "_GET_GAME_TIMER_NON_SCALED_CLIPPED")]
#[doc(alias = "_GetGameTimerNonScaledClipped")]
#[inline]
pub fn _get_game_timer_non_scaled_clipped() -> i32 {
    invoke(0xDEFC528DB7C473AB, |_| {})
}

/// `MISC::_GET_GROUND_Z_AND_MATERIAL_FOR_3D_COORD` — Native ID `0x004F7197441A49C1` (`guide`).
///
/// - FiveM Lua alias: `_GetGroundZAndMaterialFor3dCoord`
/// - C++ signature: `BOOL _GET_GROUND_Z_AND_MATERIAL_FOR_3D_COORD(Vector3 p0, int p1, int p2, Any p3, Entity p4)`
#[doc(alias = "_GET_GROUND_Z_AND_MATERIAL_FOR_3D_COORD")]
#[doc(alias = "_GetGroundZAndMaterialFor3dCoord")]
#[inline]
pub fn _get_ground_z_and_material_for_3d_coord(p0: Vector3, p1: i32, p2: i32, p3: Any, p4: Entity) -> bool {
    invoke(0x004F7197441A49C1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `MISC::_GET_ITEM_TYPE` — Native ID `0x87206AAC2372D00B` (`guide`).
///
/// - FiveM Lua alias: `_GetItemType`
/// - C++ signature: `Hash _GET_ITEM_TYPE(int p0)`
#[doc(alias = "_GET_ITEM_TYPE")]
#[doc(alias = "_GetItemType")]
#[inline]
pub fn _get_item_type(p0: i32) -> Hash {
    invoke(0x87206AAC2372D00B, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_GET_NUMBER_OF_BULLETS_IMPACTED_ENTITY` — Native ID `0x5B021AE768FCC610` (`guide`).
///
/// - FiveM Lua alias: `_GetNumberOfBulletsImpactedEntity`
/// - C++ signature: `int _GET_NUMBER_OF_BULLETS_IMPACTED_ENTITY(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_GET_NUMBER_OF_BULLETS_IMPACTED_ENTITY")]
#[doc(alias = "_GetNumberOfBulletsImpactedEntity")]
#[inline]
pub fn _get_number_of_bullets_impacted_entity(p0: Entity, p1: bool, p2: bool) -> i32 {
    invoke(0x5B021AE768FCC610, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MISC::_GET_OBJECT_FROM_INDEXED_ITEM` — Native ID `0xAFE31A23E7FECC6D` (`guide`).
///
/// - FiveM Lua alias: `_GetObjectFromIndexedItem`
/// - C++ signature: `Entity _GET_OBJECT_FROM_INDEXED_ITEM(int p0)`
#[doc(alias = "_GET_OBJECT_FROM_INDEXED_ITEM")]
#[doc(alias = "_GetObjectFromIndexedItem")]
#[inline]
pub fn _get_object_from_indexed_item(p0: i32) -> Entity {
    invoke(0xAFE31A23E7FECC6D, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_GET_PED_FROM_INDEXED_ITEM` — Native ID `0xBF98232BC004EAAC` (`guide`).
///
/// - FiveM Lua alias: `_GetPedFromIndexedItem`
/// - C++ signature: `Entity _GET_PED_FROM_INDEXED_ITEM(int p0)`
#[doc(alias = "_GET_PED_FROM_INDEXED_ITEM")]
#[doc(alias = "_GetPedFromIndexedItem")]
#[inline]
pub fn _get_ped_from_indexed_item(p0: i32) -> Entity {
    invoke(0xBF98232BC004EAAC, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_GET_STATUS_OF_SAVEGAME_OPERATION` — Native ID `0x086AC7EAE4F9A5D4` (`guide`).
///
/// - FiveM Lua alias: `_GetStatusOfSavegameOperation`
/// - C++ signature: `int _GET_STATUS_OF_SAVEGAME_OPERATION(int p0)`
#[doc(alias = "_GET_STATUS_OF_SAVEGAME_OPERATION")]
#[doc(alias = "_GetStatusOfSavegameOperation")]
#[inline]
pub fn _get_status_of_savegame_operation(p0: i32) -> i32 {
    invoke(0x086AC7EAE4F9A5D4, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_GET_VEHICLE_FROM_INDEXED_ITEM` — Native ID `0xE8C8E64C1A873751` (`guide`).
///
/// - FiveM Lua alias: `_GetVehicleFromIndexedItem`
/// - C++ signature: `Entity _GET_VEHICLE_FROM_INDEXED_ITEM(int p0)`
#[doc(alias = "_GET_VEHICLE_FROM_INDEXED_ITEM")]
#[doc(alias = "_GetVehicleFromIndexedItem")]
#[inline]
pub fn _get_vehicle_from_indexed_item(p0: i32) -> Entity {
    invoke(0xE8C8E64C1A873751, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_QUEUE_SAVEGAME_OPERATION` — Native ID `0x25B9A814D864F969` (`guide`).
///
/// - FiveM Lua alias: `_QueueSavegameOperation`
/// - C++ signature: `BOOL _QUEUE_SAVEGAME_OPERATION(int p0)`
#[doc(alias = "_QUEUE_SAVEGAME_OPERATION")]
#[doc(alias = "_QueueSavegameOperation")]
#[inline]
pub fn _queue_savegame_operation(p0: i32) -> bool {
    invoke(0x25B9A814D864F969, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_SET_WEATHER_TYPE_FROZEN` — Native ID `0x247EEB5028B53208` (`guide`).
///
/// - FiveM Lua alias: `_SetWeatherTypeFrozen`
/// - C++ signature: `void _SET_WEATHER_TYPE_FROZEN(BOOL p0)`
#[doc(alias = "_SET_WEATHER_TYPE_FROZEN")]
#[doc(alias = "_SetWeatherTypeFrozen")]
#[inline]
pub fn _set_weather_type_frozen(p0: bool) {
    invoke(0x247EEB5028B53208, |args| {
        push_arg(args, &p0);
    })
}

/// `MISC::_SHOULD_USE_24_HOUR_CLOCK` — Native ID `0xCBA0BB22FE8830DF` (`guide`).
///
/// - FiveM Lua alias: `_ShouldUse24HourClock`
/// - C++ signature: `BOOL _SHOULD_USE_24_HOUR_CLOCK()`
#[doc(alias = "_SHOULD_USE_24_HOUR_CLOCK")]
#[doc(alias = "_ShouldUse24HourClock")]
#[inline]
pub fn _should_use_24_hour_clock() -> bool {
    invoke(0xCBA0BB22FE8830DF, |_| {})
}

/// `MISC::_SHOULD_USE_METRIC_MEASUREMENTS_2` — Native ID `0x45ADEEF5A743238A` (`guide`).
///
/// - FiveM Lua alias: `_ShouldUseMetricMeasurements2`
/// - C++ signature: `BOOL _SHOULD_USE_METRIC_MEASUREMENTS_2()`
#[doc(alias = "_SHOULD_USE_METRIC_MEASUREMENTS_2")]
#[doc(alias = "_ShouldUseMetricMeasurements2")]
#[inline]
pub fn _should_use_metric_measurements_2() -> bool {
    invoke(0x45ADEEF5A743238A, |_| {})
}

/// `MISC::_SHOULD_USE_METRIC_TEMPERATURE` — Native ID `0x8A4554B000B550CD` (`guide`).
///
/// - FiveM Lua alias: `_ShouldUseMetricTemperature`
/// - C++ signature: `BOOL _SHOULD_USE_METRIC_TEMPERATURE()`
#[doc(alias = "_SHOULD_USE_METRIC_TEMPERATURE")]
#[doc(alias = "_ShouldUseMetricTemperature")]
#[inline]
pub fn _should_use_metric_temperature() -> bool {
    invoke(0x8A4554B000B550CD, |_| {})
}

/// `MISC::_SHOULD_USE_METRIC_WEIGHT` — Native ID `0x1247A15D70DBEA80` (`guide`).
///
/// - FiveM Lua alias: `_ShouldUseMetricWeight`
/// - C++ signature: `BOOL _SHOULD_USE_METRIC_WEIGHT()`
#[doc(alias = "_SHOULD_USE_METRIC_WEIGHT")]
#[doc(alias = "_ShouldUseMetricWeight")]
#[inline]
pub fn _should_use_metric_weight() -> bool {
    invoke(0x1247A15D70DBEA80, |_| {})
}
