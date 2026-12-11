//! GTA VI `MAP` native functions (26 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `MAP::BLIP_ADD_FOR_COORDS` — Native ID `0x09692FFDAAB262AC` (`corroborated`).
///
/// - FiveM Lua alias: `BlipAddForCoords`
/// - C++ signature: `int BLIP_ADD_FOR_COORDS(Hash p0, Vector3 p1)`
#[doc(alias = "BLIP_ADD_FOR_COORDS")]
#[doc(alias = "BlipAddForCoords")]
#[inline]
pub fn blip_add_for_coords(p0: Hash, p1: Vector3) -> i32 {
    invoke(0x09692FFDAAB262AC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MAP::BLIP_ADD_FOR_ENTITY` — Native ID `0x2591839EDC08B3D0` (`corroborated`).
///
/// - FiveM Lua alias: `BlipAddForEntity`
/// - C++ signature: `int BLIP_ADD_FOR_ENTITY(Hash p0, Entity p1, Hash p2, int p3, Vector3 p4, BOOL p5)`
#[doc(alias = "BLIP_ADD_FOR_ENTITY")]
#[doc(alias = "BlipAddForEntity")]
#[inline]
pub fn blip_add_for_entity(p0: Hash, p1: Entity, p2: Hash, p3: i32, p4: Vector3, p5: bool) -> i32 {
    invoke(0x2591839EDC08B3D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `MAP::BLIP_ADD_FOR_RADIUS` — Native ID `0x15C345EFBC2ED6F4` (`inferred-high`).
///
/// - FiveM Lua alias: `BlipAddForRadius`
/// - C++ signature: `int BLIP_ADD_FOR_RADIUS(Hash p0, Vector3 p1, float p2, BOOL p3)`
#[doc(alias = "BLIP_ADD_FOR_RADIUS")]
#[doc(alias = "BlipAddForRadius")]
#[inline]
pub fn blip_add_for_radius(p0: Hash, p1: Vector3, p2: f32, p3: bool) -> i32 {
    invoke(0x15C345EFBC2ED6F4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MAP::BLIP_ADD_MODIFIER` — Native ID `0x40E921D099D2C9B5` (`corroborated`).
///
/// - FiveM Lua alias: `BlipAddModifier`
/// - C++ signature: `BOOL BLIP_ADD_MODIFIER(int p0, Hash p1)`
#[doc(alias = "BLIP_ADD_MODIFIER")]
#[doc(alias = "BlipAddModifier")]
#[inline]
pub fn blip_add_modifier(p0: i32, p1: Hash) -> bool {
    invoke(0x40E921D099D2C9B5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MAP::BLIP_REMOVE_MODIFIER` — Native ID `0xC2873E904FA62842` (`corroborated`).
///
/// - FiveM Lua alias: `BlipRemoveModifier`
/// - C++ signature: `BOOL BLIP_REMOVE_MODIFIER(int p0, Hash p1)`
#[doc(alias = "BLIP_REMOVE_MODIFIER")]
#[doc(alias = "BlipRemoveModifier")]
#[inline]
pub fn blip_remove_modifier(p0: i32, p1: Hash) -> bool {
    invoke(0xC2873E904FA62842, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MAP::RESET_MINIMAP_FOW` — Native ID `0x9388A28D14C34CC7` (`corroborated`).
///
/// - FiveM Lua alias: `ResetMinimapFow`
/// - C++ signature: `void RESET_MINIMAP_FOW(Hash p0)`
#[doc(alias = "RESET_MINIMAP_FOW")]
#[doc(alias = "ResetMinimapFow")]
#[inline]
pub fn reset_minimap_fow(p0: Hash) {
    invoke(0x9388A28D14C34CC7, |args| {
        push_arg(args, &p0);
    })
}

/// `MAP::_0x054A6C54798FC8A8` — Native ID `0x054A6C54798FC8A8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x054A6C54798FC8A8`
/// - C++ signature: `BOOL _0x054A6C54798FC8A8(int p0, BOOL p1, Vector3 p2)`
#[doc(alias = "_0x054A6C54798FC8A8")]
#[doc(alias = "N_0x054A6C54798FC8A8")]
#[inline]
pub fn _0x054a6c54798fc8a8(p0: i32, p1: bool, p2: Vector3) -> bool {
    invoke(0x054A6C54798FC8A8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MAP::_0x432C7F795B63E048` — Native ID `0x432C7F795B63E048` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x432C7F795B63E048`
/// - C++ signature: `BOOL _0x432C7F795B63E048(int p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x432C7F795B63E048")]
#[doc(alias = "N_0x432C7F795B63E048")]
#[inline]
pub fn _0x432c7f795b63e048(p0: i32, p1: bool, p2: bool) -> bool {
    invoke(0x432C7F795B63E048, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MAP::_0x5733B712B1BCAFC1` — Native ID `0x5733B712B1BCAFC1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5733B712B1BCAFC1`
/// - C++ signature: `int _0x5733B712B1BCAFC1(int p0)`
#[doc(alias = "_0x5733B712B1BCAFC1")]
#[doc(alias = "N_0x5733B712B1BCAFC1")]
#[inline]
pub fn _0x5733b712b1bcafc1(p0: i32) -> i32 {
    invoke(0x5733B712B1BCAFC1, |args| {
        push_arg(args, &p0);
    })
}

/// `MAP::_0xB8122E322D15FD34` — Native ID `0xB8122E322D15FD34` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB8122E322D15FD34`
/// - C++ signature: `BOOL _0xB8122E322D15FD34(int p0, BOOL p1, int p2)`
#[doc(alias = "_0xB8122E322D15FD34")]
#[doc(alias = "N_0xB8122E322D15FD34")]
#[inline]
pub fn _0xb8122e322d15fd34(p0: i32, p1: bool, p2: i32) -> bool {
    invoke(0xB8122E322D15FD34, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MAP::_0xBC36B10812F5D5B8` — Native ID `0xBC36B10812F5D5B8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBC36B10812F5D5B8`
/// - C++ signature: `int _0xBC36B10812F5D5B8(Hash p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xBC36B10812F5D5B8")]
#[doc(alias = "N_0xBC36B10812F5D5B8")]
#[inline]
pub fn _0xbc36b10812f5d5b8(p0: Hash, p1: i32, p2: bool, p3: bool) -> i32 {
    invoke(0xBC36B10812F5D5B8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `MAP::_0xD25677C4A0CFEB4F` — Native ID `0xD25677C4A0CFEB4F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD25677C4A0CFEB4F`
/// - C++ signature: `int _0xD25677C4A0CFEB4F(int p0, int p1, Vector3 p2, BOOL p3, BOOL p4)`
#[doc(alias = "_0xD25677C4A0CFEB4F")]
#[doc(alias = "N_0xD25677C4A0CFEB4F")]
#[inline]
pub fn _0xd25677c4a0cfeb4f(p0: i32, p1: i32, p2: Vector3, p3: bool, p4: bool) -> i32 {
    invoke(0xD25677C4A0CFEB4F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `MAP::_ADD_PROP_TO_MINIMAP` — Native ID `0x57744004EC6DEFA2` (`guide`).
///
/// - FiveM Lua alias: `_AddPropToMinimap`
/// - C++ signature: `void _ADD_PROP_TO_MINIMAP(Hash p0, float p1, float p2, int p3, int p4)`
#[doc(alias = "_ADD_PROP_TO_MINIMAP")]
#[doc(alias = "_AddPropToMinimap")]
#[inline]
pub fn _add_prop_to_minimap(p0: Hash, p1: f32, p2: f32, p3: i32, p4: i32) {
    invoke(0x57744004EC6DEFA2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `MAP::_BLIP_ADD_FOR_STYLE` — Native ID `0x3D69D139C1A6C206` (`guide`).
///
/// - FiveM Lua alias: `_BlipAddForStyle`
/// - C++ signature: `int _BLIP_ADD_FOR_STYLE(Hash p0)`
#[doc(alias = "_BLIP_ADD_FOR_STYLE")]
#[doc(alias = "_BlipAddForStyle")]
#[inline]
pub fn _blip_add_for_style(p0: Hash) -> i32 {
    invoke(0x3D69D139C1A6C206, |args| {
        push_arg(args, &p0);
    })
}

/// `MAP::_BLIP_ADD_FOR_VOLUME` — Native ID `0x5CBBC18F5910F3AB` (`guide`).
///
/// - FiveM Lua alias: `_BlipAddForVolume`
/// - C++ signature: `int _BLIP_ADD_FOR_VOLUME(Hash p0, int p1, BOOL p2)`
#[doc(alias = "_BLIP_ADD_FOR_VOLUME")]
#[doc(alias = "_BlipAddForVolume")]
#[inline]
pub fn _blip_add_for_volume(p0: Hash, p1: i32, p2: bool) -> i32 {
    invoke(0x5CBBC18F5910F3AB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MAP::_BLIP_ADD_STYLE` — Native ID `0x665C250F429D2678` (`guide`).
///
/// - FiveM Lua alias: `_BlipAddStyle`
/// - C++ signature: `BOOL _BLIP_ADD_STYLE(int p0, Hash p1)`
#[doc(alias = "_BLIP_ADD_STYLE")]
#[doc(alias = "_BlipAddStyle")]
#[inline]
pub fn _blip_add_style(p0: i32, p1: Hash) -> bool {
    invoke(0x665C250F429D2678, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MAP::_BLIP_SET_STYLE` — Native ID `0x67B53D6E12269B48` (`guide`).
///
/// - FiveM Lua alias: `_BlipSetStyle`
/// - C++ signature: `BOOL _BLIP_SET_STYLE(int p0, Hash p1)`
#[doc(alias = "_BLIP_SET_STYLE")]
#[doc(alias = "_BlipSetStyle")]
#[inline]
pub fn _blip_set_style(p0: i32, p1: Hash) -> bool {
    invoke(0x67B53D6E12269B48, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MAP::_CLEAR_BLIP` — Native ID `0xD1E674FEFE46D735` (`guide`).
///
/// - FiveM Lua alias: `_ClearBlip`
/// - C++ signature: `BOOL _CLEAR_BLIP(int p0)`
#[doc(alias = "_CLEAR_BLIP")]
#[doc(alias = "_ClearBlip")]
#[inline]
pub fn _clear_blip(p0: i32) -> bool {
    invoke(0xD1E674FEFE46D735, |args| {
        push_arg(args, &p0);
    })
}

/// `MAP::_CLEAR_PAUSEMAP_COORDS` — Native ID `0xBFD357D58360B320` (`guide`).
///
/// - FiveM Lua alias: `_ClearPausemapCoords`
/// - C++ signature: `void _CLEAR_PAUSEMAP_COORDS()`
#[doc(alias = "_CLEAR_PAUSEMAP_COORDS")]
#[doc(alias = "_ClearPausemapCoords")]
#[inline]
pub fn _clear_pausemap_coords() {
    invoke(0xBFD357D58360B320, |_| {})
}

/// `MAP::_GET_WAYPOINT_COORDS` — Native ID `0x3C0878C4D64CF2F8` (`guide`).
///
/// - FiveM Lua alias: `_GetWaypointCoords`
/// - C++ signature: `Vector3 _GET_WAYPOINT_COORDS()`
#[doc(alias = "_GET_WAYPOINT_COORDS")]
#[doc(alias = "_GetWaypointCoords")]
#[inline]
pub fn _get_waypoint_coords() -> Vector3 {
    invoke(0x3C0878C4D64CF2F8, |_| {})
}

/// `MAP::_IS_BLIP_ATTACHED_TO_ANY_ENTITY` — Native ID `0x7072A1E116098987` (`guide`).
///
/// - FiveM Lua alias: `_IsBlipAttachedToAnyEntity`
/// - C++ signature: `BOOL _IS_BLIP_ATTACHED_TO_ANY_ENTITY(int p0)`
#[doc(alias = "_IS_BLIP_ATTACHED_TO_ANY_ENTITY")]
#[doc(alias = "_IsBlipAttachedToAnyEntity")]
#[inline]
pub fn _is_blip_attached_to_any_entity(p0: i32) -> bool {
    invoke(0x7072A1E116098987, |args| {
        push_arg(args, &p0);
    })
}

/// `MAP::_REMOVE_PROP_FROM_MINIMAP` — Native ID `0x5DD14C111FA80156` (`guide`).
///
/// - FiveM Lua alias: `_RemovePropFromMinimap`
/// - C++ signature: `void _REMOVE_PROP_FROM_MINIMAP(Hash p0)`
#[doc(alias = "_REMOVE_PROP_FROM_MINIMAP")]
#[doc(alias = "_RemovePropFromMinimap")]
#[inline]
pub fn _remove_prop_from_minimap(p0: Hash) {
    invoke(0x5DD14C111FA80156, |args| {
        push_arg(args, &p0);
    })
}

/// `MAP::_SET_MINIMAP_FOW_SHOULD_UPDATE` — Native ID `0x0815AC2C9CD55EF4` (`guide`).
///
/// - FiveM Lua alias: `_SetMinimapFowShouldUpdate`
/// - C++ signature: `void _SET_MINIMAP_FOW_SHOULD_UPDATE(BOOL p0, Hash p1)`
#[doc(alias = "_SET_MINIMAP_FOW_SHOULD_UPDATE")]
#[doc(alias = "_SetMinimapFowShouldUpdate")]
#[inline]
pub fn _set_minimap_fow_should_update(p0: bool, p1: Hash) {
    invoke(0x0815AC2C9CD55EF4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `MAP::_SET_MINIMAP_ZONE` — Native ID `0x439336FF59A81362` (`guide`).
///
/// - FiveM Lua alias: `_SetMinimapZone`
/// - C++ signature: `void _SET_MINIMAP_ZONE(Hash p0)`
#[doc(alias = "_SET_MINIMAP_ZONE")]
#[doc(alias = "_SetMinimapZone")]
#[inline]
pub fn _set_minimap_zone(p0: Hash) {
    invoke(0x439336FF59A81362, |args| {
        push_arg(args, &p0);
    })
}

/// `MAP::_SET_PAUSEMAP_COORDS_WITH_RADIUS` — Native ID `0xB8D738A41F77B3E7` (`guide`).
///
/// - FiveM Lua alias: `_SetPausemapCoordsWithRadius`
/// - C++ signature: `void _SET_PAUSEMAP_COORDS_WITH_RADIUS(Vector3 p0, float p1, BOOL p2)`
#[doc(alias = "_SET_PAUSEMAP_COORDS_WITH_RADIUS")]
#[doc(alias = "_SetPausemapCoordsWithRadius")]
#[inline]
pub fn _set_pausemap_coords_with_radius(p0: Vector3, p1: f32, p2: bool) {
    invoke(0xB8D738A41F77B3E7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `MAP::_TRIGGER_SONAR_BLIP_ON_ENTITY` — Native ID `0x5A3B2836F385DD76` (`guide`).
///
/// - FiveM Lua alias: `_TriggerSonarBlipOnEntity`
/// - C++ signature: `void _TRIGGER_SONAR_BLIP_ON_ENTITY(Hash p0, Entity p1, float p2)`
#[doc(alias = "_TRIGGER_SONAR_BLIP_ON_ENTITY")]
#[doc(alias = "_TriggerSonarBlipOnEntity")]
#[inline]
pub fn _trigger_sonar_blip_on_entity(p0: Hash, p1: Entity, p2: f32) {
    invoke(0x5A3B2836F385DD76, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
