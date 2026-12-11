//! GTA VI `FLOCK` native functions (4 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `FLOCK::GET_ANIMAL_TUNING_BOOL_PARAM` — Native ID `0xB5C699FCE3E66C7D` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `GetAnimalTuningBoolParam`
/// - C++ signature: `BOOL GET_ANIMAL_TUNING_BOOL_PARAM(Entity p0, int p1)`
#[doc(alias = "GET_ANIMAL_TUNING_BOOL_PARAM")]
#[doc(alias = "GetAnimalTuningBoolParam")]
#[inline]
pub fn get_animal_tuning_bool_param(p0: Entity, p1: i32) -> bool {
    invoke(0xB5C699FCE3E66C7D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `FLOCK::SET_ANIMAL_TUNING_BOOL_PARAM` — Native ID `0x05A68E78600E1FBD` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetAnimalTuningBoolParam`
/// - C++ signature: `void SET_ANIMAL_TUNING_BOOL_PARAM(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_ANIMAL_TUNING_BOOL_PARAM")]
#[doc(alias = "SetAnimalTuningBoolParam")]
#[inline]
pub fn set_animal_tuning_bool_param(p0: Entity, p1: i32, p2: bool) {
    invoke(0x05A68E78600E1FBD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `FLOCK::SET_ANIMAL_TUNING_FLOAT_PARAM` — Native ID `0x8688DBB03425DD37` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetAnimalTuningFloatParam`
/// - C++ signature: `void SET_ANIMAL_TUNING_FLOAT_PARAM(Entity p0, int p1, float p2)`
#[doc(alias = "SET_ANIMAL_TUNING_FLOAT_PARAM")]
#[doc(alias = "SetAnimalTuningFloatParam")]
#[inline]
pub fn set_animal_tuning_float_param(p0: Entity, p1: i32, p2: f32) {
    invoke(0x8688DBB03425DD37, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `FLOCK::_SET_ANIMAL_IS_WILD` — Native ID `0x320C3FF45146827B` (`guide`).
///
/// - FiveM Lua alias: `_SetAnimalIsWild`
/// - C++ signature: `void _SET_ANIMAL_IS_WILD(Entity p0, int p1)`
#[doc(alias = "_SET_ANIMAL_IS_WILD")]
#[doc(alias = "_SetAnimalIsWild")]
#[inline]
pub fn _set_animal_is_wild(p0: Entity, p1: i32) {
    invoke(0x320C3FF45146827B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
