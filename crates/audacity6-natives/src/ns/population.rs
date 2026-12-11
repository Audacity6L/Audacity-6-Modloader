//! GTA VI `POPULATION` native functions (9 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `POPULATION::DISABLE_AMBIENT_ROAD_POPULATION` — Native ID `0x577DA37A39233D5C` (`corroborated`).
///
/// - FiveM Lua alias: `DisableAmbientRoadPopulation`
/// - C++ signature: `void DISABLE_AMBIENT_ROAD_POPULATION(BOOL p0, BOOL p1)`
#[doc(alias = "DISABLE_AMBIENT_ROAD_POPULATION")]
#[doc(alias = "DisableAmbientRoadPopulation")]
#[inline]
pub fn disable_ambient_road_population(p0: bool, p1: bool) {
    invoke(0x577DA37A39233D5C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `POPULATION::ENABLE_AMBIENT_ROAD_POPULATION` — Native ID `0x1ADD715E436F420B` (`corroborated`).
///
/// - FiveM Lua alias: `EnableAmbientRoadPopulation`
/// - C++ signature: `void ENABLE_AMBIENT_ROAD_POPULATION()`
#[doc(alias = "ENABLE_AMBIENT_ROAD_POPULATION")]
#[doc(alias = "EnableAmbientRoadPopulation")]
#[inline]
pub fn enable_ambient_road_population() {
    invoke(0x1ADD715E436F420B, |_| {})
}

/// `POPULATION::GET_NUM_MODELS_IN_POPULATION_SET` — Native ID `0x2F1B8A9B5E1CE8E1` (`corroborated`).
///
/// - FiveM Lua alias: `GetNumModelsInPopulationSet`
/// - C++ signature: `Hash GET_NUM_MODELS_IN_POPULATION_SET(Hash p0)`
#[doc(alias = "GET_NUM_MODELS_IN_POPULATION_SET")]
#[doc(alias = "GetNumModelsInPopulationSet")]
#[inline]
pub fn get_num_models_in_population_set(p0: Hash) -> Hash {
    invoke(0x2F1B8A9B5E1CE8E1, |args| {
        push_arg(args, &p0);
    })
}

/// `POPULATION::GET_PED_MODEL_NAME_IN_POPULATION_SET` — Native ID `0xCC48EC61C1505E3A` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedModelNameInPopulationSet`
/// - C++ signature: `Hash GET_PED_MODEL_NAME_IN_POPULATION_SET(Hash p0, int p1)`
#[doc(alias = "GET_PED_MODEL_NAME_IN_POPULATION_SET")]
#[doc(alias = "GetPedModelNameInPopulationSet")]
#[inline]
pub fn get_ped_model_name_in_population_set(p0: Hash, p1: i32) -> Hash {
    invoke(0xCC48EC61C1505E3A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `POPULATION::_0xA95B3C2418E398C3` — Native ID `0xA95B3C2418E398C3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA95B3C2418E398C3`
/// - C++ signature: `Hash _0xA95B3C2418E398C3(Entity p0)`
#[doc(alias = "_0xA95B3C2418E398C3")]
#[doc(alias = "N_0xA95B3C2418E398C3")]
#[inline]
pub fn _0xa95b3c2418e398c3(p0: Entity) -> Hash {
    invoke(0xA95B3C2418E398C3, |args| {
        push_arg(args, &p0);
    })
}

/// `POPULATION::_0xD619914E19AA62DD` — Native ID `0xD619914E19AA62DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD619914E19AA62DD`
/// - C++ signature: `int _0xD619914E19AA62DD()`
#[doc(alias = "_0xD619914E19AA62DD")]
#[doc(alias = "N_0xD619914E19AA62DD")]
#[inline]
pub fn _0xd619914e19aa62dd() -> i32 {
    invoke(0xD619914E19AA62DD, |_| {})
}

/// `POPULATION::_ADD_AMBIENT_AVOIDANCE_RESTRICTION` — Native ID `0x6B1BD1794A92BE59` (`guide`).
///
/// - FiveM Lua alias: `_AddAmbientAvoidanceRestriction`
/// - C++ signature: `void _ADD_AMBIENT_AVOIDANCE_RESTRICTION(int p0, Hash p1, int p2, Hash p3, Hash p4, Hash p5, int p6, BOOL p7)`
#[doc(alias = "_ADD_AMBIENT_AVOIDANCE_RESTRICTION")]
#[doc(alias = "_AddAmbientAvoidanceRestriction")]
#[inline]
pub fn _add_ambient_avoidance_restriction(p0: i32, p1: Hash, p2: i32, p3: Hash, p4: Hash, p5: Hash, p6: i32, p7: bool) {
    invoke(0x6B1BD1794A92BE59, |args| {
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

/// `POPULATION::_REMOVE_AMBIENT_AVOIDANCE_RESTRICTION` — Native ID `0xF4D6BEFD8B3D4C23` (`guide`).
///
/// - FiveM Lua alias: `_RemoveAmbientAvoidanceRestriction`
/// - C++ signature: `void _REMOVE_AMBIENT_AVOIDANCE_RESTRICTION(int p0)`
#[doc(alias = "_REMOVE_AMBIENT_AVOIDANCE_RESTRICTION")]
#[doc(alias = "_RemoveAmbientAvoidanceRestriction")]
#[inline]
pub fn _remove_ambient_avoidance_restriction(p0: i32) {
    invoke(0xF4D6BEFD8B3D4C23, |args| {
        push_arg(args, &p0);
    })
}

/// `POPULATION::_SET_PED_SHOULD_IGNORE_AVOIDANCE_VOLUMES` — Native ID `0xBFE6D77B08B1ECB0` (`guide`).
///
/// - FiveM Lua alias: `_SetPedShouldIgnoreAvoidanceVolumes`
/// - C++ signature: `void _SET_PED_SHOULD_IGNORE_AVOIDANCE_VOLUMES(Entity p0, int p1)`
#[doc(alias = "_SET_PED_SHOULD_IGNORE_AVOIDANCE_VOLUMES")]
#[doc(alias = "_SetPedShouldIgnoreAvoidanceVolumes")]
#[inline]
pub fn _set_ped_should_ignore_avoidance_volumes(p0: Entity, p1: i32) {
    invoke(0xBFE6D77B08B1ECB0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
