//! GTA VI `EVENT` native functions (14 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `EVENT::IS_SHOCKING_EVENT_IN_SPHERE` — Native ID `0xF9F29CAB624B81E9` (`corroborated`).
///
/// - FiveM Lua alias: `IsShockingEventInSphere`
/// - C++ signature: `BOOL IS_SHOCKING_EVENT_IN_SPHERE(int p0, Vector3 p1, float p2)`
#[doc(alias = "IS_SHOCKING_EVENT_IN_SPHERE")]
#[doc(alias = "IsShockingEventInSphere")]
#[inline]
pub fn is_shocking_event_in_sphere(p0: i32, p1: Vector3, p2: f32) -> bool {
    invoke(0xF9F29CAB624B81E9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `EVENT::REMOVE_ALL_SHOCKING_EVENTS` — Native ID `0xD546F23B2B85E973` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveAllShockingEvents`
/// - C++ signature: `void REMOVE_ALL_SHOCKING_EVENTS(BOOL p0)`
#[doc(alias = "REMOVE_ALL_SHOCKING_EVENTS")]
#[doc(alias = "RemoveAllShockingEvents")]
#[inline]
pub fn remove_all_shocking_events(p0: bool) {
    invoke(0xD546F23B2B85E973, |args| {
        push_arg(args, &p0);
    })
}

/// `EVENT::REMOVE_ALL_SHOCKING_EVENTS_OF_TYPE` — Native ID `0xAC7B6F4BEE778C22` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveAllShockingEventsOfType`
/// - C++ signature: `void REMOVE_ALL_SHOCKING_EVENTS_OF_TYPE(Hash p0, BOOL p1)`
#[doc(alias = "REMOVE_ALL_SHOCKING_EVENTS_OF_TYPE")]
#[doc(alias = "RemoveAllShockingEventsOfType")]
#[inline]
pub fn remove_all_shocking_events_of_type(p0: Hash, p1: bool) {
    invoke(0xAC7B6F4BEE778C22, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `EVENT::REMOVE_SHOCKING_EVENT` — Native ID `0xAC5CBAA61744C33D` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveShockingEvent`
/// - C++ signature: `BOOL REMOVE_SHOCKING_EVENT(int p0)`
#[doc(alias = "REMOVE_SHOCKING_EVENT")]
#[doc(alias = "RemoveShockingEvent")]
#[inline]
pub fn remove_shocking_event(p0: i32) -> bool {
    invoke(0xAC5CBAA61744C33D, |args| {
        push_arg(args, &p0);
    })
}

/// `EVENT::REMOVE_SHOCKING_EVENT_SPAWN_BLOCKING_AREAS` — Native ID `0x9ADBDF3A24DB6FDE` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveShockingEventSpawnBlockingAreas`
/// - C++ signature: `void REMOVE_SHOCKING_EVENT_SPAWN_BLOCKING_AREAS()`
#[doc(alias = "REMOVE_SHOCKING_EVENT_SPAWN_BLOCKING_AREAS")]
#[doc(alias = "RemoveShockingEventSpawnBlockingAreas")]
#[inline]
pub fn remove_shocking_event_spawn_blocking_areas() {
    invoke(0x9ADBDF3A24DB6FDE, |_| {})
}

/// `EVENT::SET_DECISION_MAKER` — Native ID `0x3224705B751D067E` (`corroborated`).
///
/// - FiveM Lua alias: `SetDecisionMaker`
/// - C++ signature: `void SET_DECISION_MAKER(Entity p0, Hash p1)`
#[doc(alias = "SET_DECISION_MAKER")]
#[doc(alias = "SetDecisionMaker")]
#[inline]
pub fn set_decision_maker(p0: Entity, p1: Hash) {
    invoke(0x3224705B751D067E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `EVENT::SET_DECISION_MAKER_TO_DEFAULT` — Native ID `0x7C7049199463A3C7` (`corroborated`).
///
/// - FiveM Lua alias: `SetDecisionMakerToDefault`
/// - C++ signature: `void SET_DECISION_MAKER_TO_DEFAULT(Entity p0)`
#[doc(alias = "SET_DECISION_MAKER_TO_DEFAULT")]
#[doc(alias = "SetDecisionMakerToDefault")]
#[inline]
pub fn set_decision_maker_to_default(p0: Entity) {
    invoke(0x7C7049199463A3C7, |args| {
        push_arg(args, &p0);
    })
}

/// `EVENT::SUPPRESS_SHOCKING_EVENTS_NEXT_FRAME` — Native ID `0xB1B1B1967B66B052` (`corroborated`).
///
/// - FiveM Lua alias: `SuppressShockingEventsNextFrame`
/// - C++ signature: `void SUPPRESS_SHOCKING_EVENTS_NEXT_FRAME()`
#[doc(alias = "SUPPRESS_SHOCKING_EVENTS_NEXT_FRAME")]
#[doc(alias = "SuppressShockingEventsNextFrame")]
#[inline]
pub fn suppress_shocking_events_next_frame() {
    invoke(0xB1B1B1967B66B052, |_| {})
}

/// `EVENT::_ADD_MODEL_TO_EVENT_MONITOR` — Native ID `0x9BB568019F752C95` (`guide`).
///
/// - FiveM Lua alias: `_AddModelToEventMonitor`
/// - C++ signature: `void _ADD_MODEL_TO_EVENT_MONITOR(Hash p0, BOOL p1, BOOL p2)`
#[doc(alias = "_ADD_MODEL_TO_EVENT_MONITOR")]
#[doc(alias = "_AddModelToEventMonitor")]
#[inline]
pub fn _add_model_to_event_monitor(p0: Hash, p1: bool, p2: bool) {
    invoke(0x9BB568019F752C95, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `EVENT::_CREATE_SHOCKING_EVENT` — Native ID `0xC465D7B835ECEA3C` (`guide`).
///
/// - FiveM Lua alias: `_CreateShockingEvent`
/// - C++ signature: `int _CREATE_SHOCKING_EVENT(Any p0)`
#[doc(alias = "_CREATE_SHOCKING_EVENT")]
#[doc(alias = "_CreateShockingEvent")]
#[inline]
pub fn _create_shocking_event(p0: Any) -> i32 {
    invoke(0xC465D7B835ECEA3C, |args| {
        push_arg(args, &p0);
    })
}

/// `EVENT::_EVENT_FLUSH_ALL_EVENT_TRACKERS` — Native ID `0x391E1C575270DBDB` (`guide`).
///
/// - FiveM Lua alias: `_EventFlushAllEventTrackers`
/// - C++ signature: `void _EVENT_FLUSH_ALL_EVENT_TRACKERS(Entity p0)`
#[doc(alias = "_EVENT_FLUSH_ALL_EVENT_TRACKERS")]
#[doc(alias = "_EventFlushAllEventTrackers")]
#[inline]
pub fn _event_flush_all_event_trackers(p0: Entity) {
    invoke(0x391E1C575270DBDB, |args| {
        push_arg(args, &p0);
    })
}

/// `EVENT::_EVENT_GET_SOURCE_ENTITY_FROM_EVENT` — Native ID `0x315A427E7DD5FFE4` (`guide`).
///
/// - FiveM Lua alias: `_EventGetSourceEntityFromEvent`
/// - C++ signature: `Entity _EVENT_GET_SOURCE_ENTITY_FROM_EVENT(Entity p0, Hash p1, int p2, int p3)`
#[doc(alias = "_EVENT_GET_SOURCE_ENTITY_FROM_EVENT")]
#[doc(alias = "_EventGetSourceEntityFromEvent")]
#[inline]
pub fn _event_get_source_entity_from_event(p0: Entity, p1: Hash, p2: i32, p3: i32) -> Entity {
    invoke(0x315A427E7DD5FFE4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `EVENT::_EVENT_GET_TIME_SINCE_EVENT` — Native ID `0x916B012A395823AB` (`guide`).
///
/// - FiveM Lua alias: `_EventGetTimeSinceEvent`
/// - C++ signature: `int _EVENT_GET_TIME_SINCE_EVENT(Entity p0, Hash p1, int p2, int p3)`
#[doc(alias = "_EVENT_GET_TIME_SINCE_EVENT")]
#[doc(alias = "_EventGetTimeSinceEvent")]
#[inline]
pub fn _event_get_time_since_event(p0: Entity, p1: Hash, p2: i32, p3: i32) -> i32 {
    invoke(0x916B012A395823AB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `EVENT::_SET_EVENT_TRACKER_FOR_PED` — Native ID `0xC2C39DAF44E1BE22` (`guide`).
///
/// - FiveM Lua alias: `_SetEventTrackerForPed`
/// - C++ signature: `void _SET_EVENT_TRACKER_FOR_PED(Entity p0, int p1, int p2)`
#[doc(alias = "_SET_EVENT_TRACKER_FOR_PED")]
#[doc(alias = "_SetEventTrackerForPed")]
#[inline]
pub fn _set_event_tracker_for_ped(p0: Entity, p1: i32, p2: i32) {
    invoke(0xC2C39DAF44E1BE22, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
