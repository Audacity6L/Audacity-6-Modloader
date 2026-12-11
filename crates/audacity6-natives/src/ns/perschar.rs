//! GTA VI `PERSCHAR` native functions (17 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `PERSCHAR::VI_GET_PERSCHAR_CHARACTER_HASH` — Native ID `0xE14D40F7F7B2B95D` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetPerscharCharacterHash`
/// - C++ signature: `int VI_GET_PERSCHAR_CHARACTER_HASH(Entity p0)`
#[doc(alias = "VI_GET_PERSCHAR_CHARACTER_HASH")]
#[doc(alias = "ViGetPerscharCharacterHash")]
#[inline]
pub fn vi_get_perschar_character_hash(p0: Entity) -> i32 {
    invoke(0xE14D40F7F7B2B95D, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::VI_GET_PERSISTENT_CHARACTER` — Native ID `0xCFF4391AEED220A9` (`verified-descriptive`).
///
/// - FiveM Lua alias: `ViGetPersistentCharacter`
/// - C++ signature: `Entity VI_GET_PERSISTENT_CHARACTER(Hash p0)`
#[doc(alias = "VI_GET_PERSISTENT_CHARACTER")]
#[doc(alias = "ViGetPersistentCharacter")]
#[inline]
pub fn vi_get_persistent_character(p0: Hash) -> Entity {
    invoke(0xCFF4391AEED220A9, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_CREATE_PERSISTENT_CHARACTER` — Native ID `0x9A7C26AEB0891C98` (`guide`).
///
/// - FiveM Lua alias: `_CreatePersistentCharacter`
/// - C++ signature: `Entity _CREATE_PERSISTENT_CHARACTER(Hash p0)`
#[doc(alias = "_CREATE_PERSISTENT_CHARACTER")]
#[doc(alias = "_CreatePersistentCharacter")]
#[inline]
pub fn _create_persistent_character(p0: Hash) -> Entity {
    invoke(0x9A7C26AEB0891C98, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_DELETE_PERSCHAR` — Native ID `0xB2A0083F03883A4B` (`guide`).
///
/// - FiveM Lua alias: `_DeletePerschar`
/// - C++ signature: `void _DELETE_PERSCHAR(Entity p0)`
#[doc(alias = "_DELETE_PERSCHAR")]
#[doc(alias = "_DeletePerschar")]
#[inline]
pub fn _delete_perschar(p0: Entity) {
    invoke(0xB2A0083F03883A4B, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_FORCE_DESPAWN_PERSCHAR` — Native ID `0x093C2D7884DFB077` (`guide`).
///
/// - FiveM Lua alias: `_ForceDespawnPerschar`
/// - C++ signature: `void _FORCE_DESPAWN_PERSCHAR(Entity p0)`
#[doc(alias = "_FORCE_DESPAWN_PERSCHAR")]
#[doc(alias = "_ForceDespawnPerschar")]
#[inline]
pub fn _force_despawn_perschar(p0: Entity) {
    invoke(0x093C2D7884DFB077, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_FORCE_SPAWN_PERSCHAR` — Native ID `0x88668B8DF3523C56` (`guide`).
///
/// - FiveM Lua alias: `_ForceSpawnPerschar`
/// - C++ signature: `Entity _FORCE_SPAWN_PERSCHAR(Entity p0)`
#[doc(alias = "_FORCE_SPAWN_PERSCHAR")]
#[doc(alias = "_ForceSpawnPerschar")]
#[inline]
pub fn _force_spawn_perschar(p0: Entity) -> Entity {
    invoke(0x88668B8DF3523C56, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_GET_PERSCHAR_INDEX_FROM_PED_INDEX` — Native ID `0xC2AFEF69CD5E1C47` (`guide`).
///
/// - FiveM Lua alias: `_GetPerscharIndexFromPedIndex`
/// - C++ signature: `Entity _GET_PERSCHAR_INDEX_FROM_PED_INDEX(Entity p0)`
#[doc(alias = "_GET_PERSCHAR_INDEX_FROM_PED_INDEX")]
#[doc(alias = "_GetPerscharIndexFromPedIndex")]
#[inline]
pub fn _get_perschar_index_from_ped_index(p0: Entity) -> Entity {
    invoke(0xC2AFEF69CD5E1C47, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_GET_PERSCHAR_MODEL_NAME` — Native ID `0x39FE8C2E5FF208F9` (`guide`).
///
/// - FiveM Lua alias: `_GetPerscharModelName`
/// - C++ signature: `Hash _GET_PERSCHAR_MODEL_NAME(Hash p0)`
#[doc(alias = "_GET_PERSCHAR_MODEL_NAME")]
#[doc(alias = "_GetPerscharModelName")]
#[inline]
pub fn _get_perschar_model_name(p0: Hash) -> Hash {
    invoke(0x39FE8C2E5FF208F9, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_GET_PERSCHAR_OUTFIT` — Native ID `0x8213FCAC2369AA2B` (`guide`).
///
/// - FiveM Lua alias: `_GetPerscharOutfit`
/// - C++ signature: `Hash _GET_PERSCHAR_OUTFIT(Hash p0)`
#[doc(alias = "_GET_PERSCHAR_OUTFIT")]
#[doc(alias = "_GetPerscharOutfit")]
#[inline]
pub fn _get_perschar_outfit(p0: Hash) -> Hash {
    invoke(0x8213FCAC2369AA2B, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_GET_PERSCHAR_PED_INDEX` — Native ID `0x9351E011CE38F58E` (`guide`).
///
/// - FiveM Lua alias: `_GetPerscharPedIndex`
/// - C++ signature: `Entity _GET_PERSCHAR_PED_INDEX(Entity p0)`
#[doc(alias = "_GET_PERSCHAR_PED_INDEX")]
#[doc(alias = "_GetPerscharPedIndex")]
#[inline]
pub fn _get_perschar_ped_index(p0: Entity) -> Entity {
    invoke(0x9351E011CE38F58E, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_IS_PERSISTENT_CHARACTER_DEAD` — Native ID `0x59F8BD2814674C73` (`guide`).
///
/// - FiveM Lua alias: `_IsPersistentCharacterDead`
/// - C++ signature: `BOOL _IS_PERSISTENT_CHARACTER_DEAD(Entity p0)`
#[doc(alias = "_IS_PERSISTENT_CHARACTER_DEAD")]
#[doc(alias = "_IsPersistentCharacterDead")]
#[inline]
pub fn _is_persistent_character_dead(p0: Entity) -> bool {
    invoke(0x59F8BD2814674C73, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_IS_PERSISTENT_CHARACTER_VALID` — Native ID `0x6ECCAA0C7FF20C03` (`guide`).
///
/// - FiveM Lua alias: `_IsPersistentCharacterValid`
/// - C++ signature: `BOOL _IS_PERSISTENT_CHARACTER_VALID(Entity p0)`
#[doc(alias = "_IS_PERSISTENT_CHARACTER_VALID")]
#[doc(alias = "_IsPersistentCharacterValid")]
#[inline]
pub fn _is_persistent_character_valid(p0: Entity) -> bool {
    invoke(0x6ECCAA0C7FF20C03, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_RESET_PERSCHAR_SCHEDULE` — Native ID `0x6D32BF9374BBD8C5` (`guide`).
///
/// - FiveM Lua alias: `_ResetPerscharSchedule`
/// - C++ signature: `void _RESET_PERSCHAR_SCHEDULE(Hash p0)`
#[doc(alias = "_RESET_PERSCHAR_SCHEDULE")]
#[doc(alias = "_ResetPerscharSchedule")]
#[inline]
pub fn _reset_perschar_schedule(p0: Hash) {
    invoke(0x6D32BF9374BBD8C5, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_RETASK_PERSISTENT_CHARACTER` — Native ID `0x8023FCE99CE32D28` (`guide`).
///
/// - FiveM Lua alias: `_RetaskPersistentCharacter`
/// - C++ signature: `void _RETASK_PERSISTENT_CHARACTER(Entity p0)`
#[doc(alias = "_RETASK_PERSISTENT_CHARACTER")]
#[doc(alias = "_RetaskPersistentCharacter")]
#[inline]
pub fn _retask_persistent_character(p0: Entity) {
    invoke(0x8023FCE99CE32D28, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_REVIVE_PERSCHAR` — Native ID `0x687EADEAB6573D32` (`guide`).
///
/// - FiveM Lua alias: `_RevivePerschar`
/// - C++ signature: `BOOL _REVIVE_PERSCHAR(Entity p0)`
#[doc(alias = "_REVIVE_PERSCHAR")]
#[doc(alias = "_RevivePerschar")]
#[inline]
pub fn _revive_perschar(p0: Entity) -> bool {
    invoke(0x687EADEAB6573D32, |args| {
        push_arg(args, &p0);
    })
}

/// `PERSCHAR::_SET_PERSCHAR_OUTFIT` — Native ID `0x12E2F421D207632D` (`guide`).
///
/// - FiveM Lua alias: `_SetPerscharOutfit`
/// - C++ signature: `void _SET_PERSCHAR_OUTFIT(Hash p0, Hash p1)`
#[doc(alias = "_SET_PERSCHAR_OUTFIT")]
#[doc(alias = "_SetPerscharOutfit")]
#[inline]
pub fn _set_perschar_outfit(p0: Hash, p1: Hash) {
    invoke(0x12E2F421D207632D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PERSCHAR::_SET_PERSCHAR_SCHEDULE` — Native ID `0x513A2986E7829A0C` (`guide`).
///
/// - FiveM Lua alias: `_SetPerscharSchedule`
/// - C++ signature: `void _SET_PERSCHAR_SCHEDULE(Hash p0, int p1)`
#[doc(alias = "_SET_PERSCHAR_SCHEDULE")]
#[doc(alias = "_SetPerscharSchedule")]
#[inline]
pub fn _set_perschar_schedule(p0: Hash, p1: i32) {
    invoke(0x513A2986E7829A0C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
