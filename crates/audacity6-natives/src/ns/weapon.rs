//! GTA VI `WEAPON` native functions (97 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `WEAPON::CLEAR_PED_LAST_WEAPON_DAMAGE` — Native ID `0x39A0971BF78270B4` (`corroborated`).
///
/// - FiveM Lua alias: `ClearPedLastWeaponDamage`
/// - C++ signature: `void CLEAR_PED_LAST_WEAPON_DAMAGE(Entity p0)`
#[doc(alias = "CLEAR_PED_LAST_WEAPON_DAMAGE")]
#[doc(alias = "ClearPedLastWeaponDamage")]
#[inline]
pub fn clear_ped_last_weapon_damage(p0: Entity) {
    invoke(0x39A0971BF78270B4, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::GET_BEST_PED_SHORTARM_GUID` — Native ID `0xB83308C90AD426B4` (`corroborated`).
///
/// - FiveM Lua alias: `GetBestPedShortarmGuid`
/// - C++ signature: `void GET_BEST_PED_SHORTARM_GUID(Entity p0, Any p1, BOOL p2, BOOL p3)`
#[doc(alias = "GET_BEST_PED_SHORTARM_GUID")]
#[doc(alias = "GetBestPedShortarmGuid")]
#[inline]
pub fn get_best_ped_shortarm_guid(p0: Entity, p1: Any, p2: bool, p3: bool) {
    invoke(0xB83308C90AD426B4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::GET_BEST_PED_WEAPON` — Native ID `0x7477751D7B7C1671` (`corroborated`).
///
/// - FiveM Lua alias: `GetBestPedWeapon`
/// - C++ signature: `Hash GET_BEST_PED_WEAPON(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "GET_BEST_PED_WEAPON")]
#[doc(alias = "GetBestPedWeapon")]
#[inline]
pub fn get_best_ped_weapon(p0: Entity, p1: bool, p2: bool) -> Hash {
    invoke(0x7477751D7B7C1671, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::GET_CURRENT_PED_VEHICLE_WEAPON` — Native ID `0x32C7CD23EFE8A7D4` (`corroborated`).
///
/// - FiveM Lua alias: `GetCurrentPedVehicleWeapon`
/// - C++ signature: `BOOL GET_CURRENT_PED_VEHICLE_WEAPON(Entity p0, Any p1)`
#[doc(alias = "GET_CURRENT_PED_VEHICLE_WEAPON")]
#[doc(alias = "GetCurrentPedVehicleWeapon")]
#[inline]
pub fn get_current_ped_vehicle_weapon(p0: Entity, p1: Any) -> bool {
    invoke(0x32C7CD23EFE8A7D4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::GET_CURRENT_PED_WEAPON` — Native ID `0x465FE2ABC5781BB4` (`corroborated`).
///
/// - FiveM Lua alias: `GetCurrentPedWeapon`
/// - C++ signature: `BOOL GET_CURRENT_PED_WEAPON(Entity p0, Any p1, int p2, BOOL p3)`
#[doc(alias = "GET_CURRENT_PED_WEAPON")]
#[doc(alias = "GetCurrentPedWeapon")]
#[inline]
pub fn get_current_ped_weapon(p0: Entity, p1: Any, p2: i32, p3: bool) -> bool {
    invoke(0x465FE2ABC5781BB4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::GET_CURRENT_PED_WEAPON_ENTITY_INDEX` — Native ID `0x650F4A03C4C6F56C` (`corroborated`).
///
/// - FiveM Lua alias: `GetCurrentPedWeaponEntityIndex`
/// - C++ signature: `Entity GET_CURRENT_PED_WEAPON_ENTITY_INDEX(Entity p0, int p1)`
#[doc(alias = "GET_CURRENT_PED_WEAPON_ENTITY_INDEX")]
#[doc(alias = "GetCurrentPedWeaponEntityIndex")]
#[inline]
pub fn get_current_ped_weapon_entity_index(p0: Entity, p1: i32) -> Entity {
    invoke(0x650F4A03C4C6F56C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::GET_MAX_AMMO` — Native ID `0x85DF36CC23E9EDD3` (`corroborated`).
///
/// - FiveM Lua alias: `GetMaxAmmo`
/// - C++ signature: `BOOL GET_MAX_AMMO(Entity p0, Any p1, Hash p2)`
#[doc(alias = "GET_MAX_AMMO")]
#[doc(alias = "GetMaxAmmo")]
#[inline]
pub fn get_max_ammo(p0: Entity, p1: Any, p2: Hash) -> bool {
    invoke(0x85DF36CC23E9EDD3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::GET_MAX_AMMO_IN_CLIP` — Native ID `0x15769D055C723003` (`corroborated`).
///
/// - FiveM Lua alias: `GetMaxAmmoInClip`
/// - C++ signature: `int GET_MAX_AMMO_IN_CLIP(Entity p0, Hash p1)`
#[doc(alias = "GET_MAX_AMMO_IN_CLIP")]
#[doc(alias = "GetMaxAmmoInClip")]
#[inline]
pub fn get_max_ammo_in_clip(p0: Entity, p1: Hash) -> i32 {
    invoke(0x15769D055C723003, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::GET_PED_AMMO_BY_TYPE` — Native ID `0xAA86B93EC62DDFCE` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedAmmoByType`
/// - C++ signature: `int GET_PED_AMMO_BY_TYPE(Entity p0, Hash p1)`
#[doc(alias = "GET_PED_AMMO_BY_TYPE")]
#[doc(alias = "GetPedAmmoByType")]
#[inline]
pub fn get_ped_ammo_by_type(p0: Entity, p1: Hash) -> i32 {
    invoke(0xAA86B93EC62DDFCE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::GET_PED_AMMO_TYPE_FROM_WEAPON` — Native ID `0xCD94608B80152C74` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedAmmoTypeFromWeapon`
/// - C++ signature: `Hash GET_PED_AMMO_TYPE_FROM_WEAPON(Entity p0, Hash p1)`
#[doc(alias = "GET_PED_AMMO_TYPE_FROM_WEAPON")]
#[doc(alias = "GetPedAmmoTypeFromWeapon")]
#[inline]
pub fn get_ped_ammo_type_from_weapon(p0: Entity, p1: Hash) -> Hash {
    invoke(0xCD94608B80152C74, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::GET_PED_WEAPON_GUID_AT_ATTACH_POINT` — Native ID `0xA71ADD9A96D61DDE` (`corroborated`).
///
/// - FiveM Lua alias: `GetPedWeaponGuidAtAttachPoint`
/// - C++ signature: `BOOL GET_PED_WEAPON_GUID_AT_ATTACH_POINT(Entity p0, int p1, int p2, BOOL p3)`
#[doc(alias = "GET_PED_WEAPON_GUID_AT_ATTACH_POINT")]
#[doc(alias = "GetPedWeaponGuidAtAttachPoint")]
#[inline]
pub fn get_ped_weapon_guid_at_attach_point(p0: Entity, p1: i32, p2: i32, p3: bool) -> bool {
    invoke(0xA71ADD9A96D61DDE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::GET_WEAPONTYPE_GROUP` — Native ID `0xAE6600DA1235EB35` (`corroborated`).
///
/// - FiveM Lua alias: `GetWeapontypeGroup`
/// - C++ signature: `Hash GET_WEAPONTYPE_GROUP(Hash p0)`
#[doc(alias = "GET_WEAPONTYPE_GROUP")]
#[doc(alias = "GetWeapontypeGroup")]
#[inline]
pub fn get_weapontype_group(p0: Hash) -> Hash {
    invoke(0xAE6600DA1235EB35, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::GET_WEAPON_OBJECT_FROM_PED` — Native ID `0x4BFA2EE339598764` (`corroborated`).
///
/// - FiveM Lua alias: `GetWeaponObjectFromPed`
/// - C++ signature: `Entity GET_WEAPON_OBJECT_FROM_PED(Entity p0)`
#[doc(alias = "GET_WEAPON_OBJECT_FROM_PED")]
#[doc(alias = "GetWeaponObjectFromPed")]
#[inline]
pub fn get_weapon_object_from_ped(p0: Entity) -> Entity {
    invoke(0x4BFA2EE339598764, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::GET_WEAPON_OBJECT_TINT_INDEX` — Native ID `0xCBF8B37FBB89EB79` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetWeaponObjectTintIndex`
/// - C++ signature: `int GET_WEAPON_OBJECT_TINT_INDEX(Entity p0)`
#[doc(alias = "GET_WEAPON_OBJECT_TINT_INDEX")]
#[doc(alias = "GetWeaponObjectTintIndex")]
#[inline]
pub fn get_weapon_object_tint_index(p0: Entity) -> i32 {
    invoke(0xCBF8B37FBB89EB79, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::HAS_PED_GOT_WEAPON` — Native ID `0x770BD74372134FD0` (`corroborated`).
///
/// - FiveM Lua alias: `HasPedGotWeapon`
/// - C++ signature: `BOOL HAS_PED_GOT_WEAPON(Entity p0, Hash p1, int p2, BOOL p3)`
#[doc(alias = "HAS_PED_GOT_WEAPON")]
#[doc(alias = "HasPedGotWeapon")]
#[inline]
pub fn has_ped_got_weapon(p0: Entity, p1: Hash, p2: i32, p3: bool) -> bool {
    invoke(0x770BD74372134FD0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::HAS_VEHICLE_GOT_PROJECTILE_ATTACHED` — Native ID `0xB82FF7B0B35A7223` (`inferred-medium`).
///
/// - FiveM Lua alias: `HasVehicleGotProjectileAttached`
/// - C++ signature: `BOOL HAS_VEHICLE_GOT_PROJECTILE_ATTACHED(Entity p0, Entity p1, Hash p2, int p3)`
#[doc(alias = "HAS_VEHICLE_GOT_PROJECTILE_ATTACHED")]
#[doc(alias = "HasVehicleGotProjectileAttached")]
#[inline]
pub fn has_vehicle_got_projectile_attached(p0: Entity, p1: Entity, p2: Hash, p3: i32) -> bool {
    invoke(0xB82FF7B0B35A7223, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::HIDE_PED_WEAPON_FOR_SCRIPTED_CUTSCENE` — Native ID `0x68F53F867A8BBED0` (`inferred-medium`).
///
/// - FiveM Lua alias: `HidePedWeaponForScriptedCutscene`
/// - C++ signature: `void HIDE_PED_WEAPON_FOR_SCRIPTED_CUTSCENE(Entity p0, int p1)`
#[doc(alias = "HIDE_PED_WEAPON_FOR_SCRIPTED_CUTSCENE")]
#[doc(alias = "HidePedWeaponForScriptedCutscene")]
#[inline]
pub fn hide_ped_weapon_for_scripted_cutscene(p0: Entity, p1: i32) {
    invoke(0x68F53F867A8BBED0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::IS_PED_ARMED` — Native ID `0xF5C1568E3496F097` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedArmed`
/// - C++ signature: `BOOL IS_PED_ARMED(Entity p0, int p1)`
#[doc(alias = "IS_PED_ARMED")]
#[doc(alias = "IsPedArmed")]
#[inline]
pub fn is_ped_armed(p0: Entity, p1: i32) -> bool {
    invoke(0xF5C1568E3496F097, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::IS_PED_CARRYING_WEAPON` — Native ID `0x2BD74AAD0D65E791` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedCarryingWeapon`
/// - C++ signature: `BOOL IS_PED_CARRYING_WEAPON(Entity p0, Hash p1)`
#[doc(alias = "IS_PED_CARRYING_WEAPON")]
#[doc(alias = "IsPedCarryingWeapon")]
#[inline]
pub fn is_ped_carrying_weapon(p0: Entity, p1: Hash) -> bool {
    invoke(0x2BD74AAD0D65E791, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::IS_PED_WEAPON_READY_TO_SHOOT` — Native ID `0x0D0D98B647F35D6B` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedWeaponReadyToShoot`
/// - C++ signature: `BOOL IS_PED_WEAPON_READY_TO_SHOOT(Entity p0)`
#[doc(alias = "IS_PED_WEAPON_READY_TO_SHOOT")]
#[doc(alias = "IsPedWeaponReadyToShoot")]
#[inline]
pub fn is_ped_weapon_ready_to_shoot(p0: Entity) -> bool {
    invoke(0x0D0D98B647F35D6B, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::IS_WEAPON_A_GUN` — Native ID `0x114246A28FA41D68` (`corroborated`).
///
/// - FiveM Lua alias: `IsWeaponAGun`
/// - C++ signature: `BOOL IS_WEAPON_A_GUN(Hash p0)`
#[doc(alias = "IS_WEAPON_A_GUN")]
#[doc(alias = "IsWeaponAGun")]
#[inline]
pub fn is_weapon_a_gun(p0: Hash) -> bool {
    invoke(0x114246A28FA41D68, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::IS_WEAPON_MELEE_WEAPON` — Native ID `0x2BDFBF256A6C7C23` (`corroborated`).
///
/// - FiveM Lua alias: `IsWeaponMeleeWeapon`
/// - C++ signature: `BOOL IS_WEAPON_MELEE_WEAPON(Hash p0)`
#[doc(alias = "IS_WEAPON_MELEE_WEAPON")]
#[doc(alias = "IsWeaponMeleeWeapon")]
#[inline]
pub fn is_weapon_melee_weapon(p0: Hash) -> bool {
    invoke(0x2BDFBF256A6C7C23, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::IS_WEAPON_PISTOL` — Native ID `0xCE1125492239B0A1` (`corroborated`).
///
/// - FiveM Lua alias: `IsWeaponPistol`
/// - C++ signature: `BOOL IS_WEAPON_PISTOL(Hash p0)`
#[doc(alias = "IS_WEAPON_PISTOL")]
#[doc(alias = "IsWeaponPistol")]
#[inline]
pub fn is_weapon_pistol(p0: Hash) -> bool {
    invoke(0xCE1125492239B0A1, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::IS_WEAPON_REPEATER` — Native ID `0x4FF564622CF523FA` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsWeaponRepeater`
/// - C++ signature: `BOOL IS_WEAPON_REPEATER(Hash p0)`
#[doc(alias = "IS_WEAPON_REPEATER")]
#[doc(alias = "IsWeaponRepeater")]
#[inline]
pub fn is_weapon_repeater(p0: Hash) -> bool {
    invoke(0x4FF564622CF523FA, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::IS_WEAPON_REVOLVER` — Native ID `0xA57DCD443DED0E2F` (`corroborated`).
///
/// - FiveM Lua alias: `IsWeaponRevolver`
/// - C++ signature: `BOOL IS_WEAPON_REVOLVER(Hash p0)`
#[doc(alias = "IS_WEAPON_REVOLVER")]
#[doc(alias = "IsWeaponRevolver")]
#[inline]
pub fn is_weapon_revolver(p0: Hash) -> bool {
    invoke(0xA57DCD443DED0E2F, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::IS_WEAPON_RIFLE` — Native ID `0x81403BDFF57DCE84` (`corroborated`).
///
/// - FiveM Lua alias: `IsWeaponRifle`
/// - C++ signature: `BOOL IS_WEAPON_RIFLE(Hash p0)`
#[doc(alias = "IS_WEAPON_RIFLE")]
#[doc(alias = "IsWeaponRifle")]
#[inline]
pub fn is_weapon_rifle(p0: Hash) -> bool {
    invoke(0x81403BDFF57DCE84, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::IS_WEAPON_SHOTGUN` — Native ID `0xB1316A2A38AC79E8` (`corroborated`).
///
/// - FiveM Lua alias: `IsWeaponShotgun`
/// - C++ signature: `BOOL IS_WEAPON_SHOTGUN(Hash p0)`
#[doc(alias = "IS_WEAPON_SHOTGUN")]
#[doc(alias = "IsWeaponShotgun")]
#[inline]
pub fn is_weapon_shotgun(p0: Hash) -> bool {
    invoke(0xB1316A2A38AC79E8, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::IS_WEAPON_VALID` — Native ID `0xA30CCB4C6C838EE9` (`corroborated`).
///
/// - FiveM Lua alias: `IsWeaponValid`
/// - C++ signature: `BOOL IS_WEAPON_VALID(Hash p0)`
#[doc(alias = "IS_WEAPON_VALID")]
#[doc(alias = "IsWeaponValid")]
#[inline]
pub fn is_weapon_valid(p0: Hash) -> bool {
    invoke(0xA30CCB4C6C838EE9, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::MAKE_PED_DROP_WEAPON` — Native ID `0x1AFD2C98310B39A2` (`corroborated`).
///
/// - FiveM Lua alias: `MakePedDropWeapon`
/// - C++ signature: `Entity MAKE_PED_DROP_WEAPON(Entity p0, BOOL p1, int p2, BOOL p3, BOOL p4)`
#[doc(alias = "MAKE_PED_DROP_WEAPON")]
#[doc(alias = "MakePedDropWeapon")]
#[inline]
pub fn make_ped_drop_weapon(p0: Entity, p1: bool, p2: i32, p3: bool, p4: bool) -> Entity {
    invoke(0x1AFD2C98310B39A2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `WEAPON::MAKE_PED_RELOAD` — Native ID `0x008104EC861E1AEE` (`corroborated`).
///
/// - FiveM Lua alias: `MakePedReload`
/// - C++ signature: `BOOL MAKE_PED_RELOAD(Entity p0)`
#[doc(alias = "MAKE_PED_RELOAD")]
#[doc(alias = "MakePedReload")]
#[inline]
pub fn make_ped_reload(p0: Entity) -> bool {
    invoke(0x008104EC861E1AEE, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::SET_ALLOW_ANY_WEAPON_DROP` — Native ID `0x9827464987FCF387` (`corroborated`).
///
/// - FiveM Lua alias: `SetAllowAnyWeaponDrop`
/// - C++ signature: `void SET_ALLOW_ANY_WEAPON_DROP(Entity p0, BOOL p1)`
#[doc(alias = "SET_ALLOW_ANY_WEAPON_DROP")]
#[doc(alias = "SetAllowAnyWeaponDrop")]
#[inline]
pub fn set_allow_any_weapon_drop(p0: Entity, p1: bool) {
    invoke(0x9827464987FCF387, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::SET_AMMO_IN_CLIP` — Native ID `0x29A34B68232D56CB` (`corroborated`).
///
/// - FiveM Lua alias: `SetAmmoInClip`
/// - C++ signature: `BOOL SET_AMMO_IN_CLIP(Entity p0, Hash p1, int p2)`
#[doc(alias = "SET_AMMO_IN_CLIP")]
#[doc(alias = "SetAmmoInClip")]
#[inline]
pub fn set_ammo_in_clip(p0: Entity, p1: Hash, p2: i32) -> bool {
    invoke(0x29A34B68232D56CB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::SET_CURRENT_PED_VEHICLE_WEAPON` — Native ID `0x3D3C62558A3AA67C` (`corroborated`).
///
/// - FiveM Lua alias: `SetCurrentPedVehicleWeapon`
/// - C++ signature: `BOOL SET_CURRENT_PED_VEHICLE_WEAPON(Entity p0, Hash p1)`
#[doc(alias = "SET_CURRENT_PED_VEHICLE_WEAPON")]
#[doc(alias = "SetCurrentPedVehicleWeapon")]
#[inline]
pub fn set_current_ped_vehicle_weapon(p0: Entity, p1: Hash) -> bool {
    invoke(0x3D3C62558A3AA67C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::SET_CURRENT_PED_WEAPON` — Native ID `0xAB6883F352096D4D` (`corroborated`).
///
/// - FiveM Lua alias: `SetCurrentPedWeapon`
/// - C++ signature: `void SET_CURRENT_PED_WEAPON(Entity p0, Hash p1, BOOL p2, int p3, BOOL p4, BOOL p5, int p6)`
#[doc(alias = "SET_CURRENT_PED_WEAPON")]
#[doc(alias = "SetCurrentPedWeapon")]
#[inline]
pub fn set_current_ped_weapon(p0: Entity, p1: Hash, p2: bool, p3: i32, p4: bool, p5: bool, p6: i32) {
    invoke(0xAB6883F352096D4D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `WEAPON::SET_CURRENT_PED_WEAPON_BY_GUID` — Native ID `0xC2A86DC7ED046A01` (`corroborated`).
///
/// - FiveM Lua alias: `SetCurrentPedWeaponByGuid`
/// - C++ signature: `void SET_CURRENT_PED_WEAPON_BY_GUID(Entity p0, Any p1, BOOL p2, int p3, BOOL p4, BOOL p5, int p6)`
#[doc(alias = "SET_CURRENT_PED_WEAPON_BY_GUID")]
#[doc(alias = "SetCurrentPedWeaponByGuid")]
#[inline]
pub fn set_current_ped_weapon_by_guid(p0: Entity, p1: Any, p2: bool, p3: i32, p4: bool, p5: bool, p6: i32) {
    invoke(0xC2A86DC7ED046A01, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `WEAPON::SET_PED_AMMO_BY_TYPE` — Native ID `0xEE189281A02E1E0F` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedAmmoByType`
/// - C++ signature: `void SET_PED_AMMO_BY_TYPE(Entity p0, Hash p1, int p2, Hash p3)`
#[doc(alias = "SET_PED_AMMO_BY_TYPE")]
#[doc(alias = "SetPedAmmoByType")]
#[inline]
pub fn set_ped_ammo_by_type(p0: Entity, p1: Hash, p2: i32, p3: Hash) {
    invoke(0xEE189281A02E1E0F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::SET_PED_CHANCE_OF_FIRING_BLANKS` — Native ID `0x6DD4FCE4589628AC` (`inferred-high`).
///
/// - FiveM Lua alias: `SetPedChanceOfFiringBlanks`
/// - C++ signature: `void SET_PED_CHANCE_OF_FIRING_BLANKS(Entity p0, float p1, float p2)`
#[doc(alias = "SET_PED_CHANCE_OF_FIRING_BLANKS")]
#[doc(alias = "SetPedChanceOfFiringBlanks")]
#[inline]
pub fn set_ped_chance_of_firing_blanks(p0: Entity, p1: f32, p2: f32) {
    invoke(0x6DD4FCE4589628AC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::SET_PED_CURRENT_WEAPON_VISIBLE` — Native ID `0x0212658FF8DA5B33` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedCurrentWeaponVisible`
/// - C++ signature: `void SET_PED_CURRENT_WEAPON_VISIBLE(Entity p0, BOOL p1, BOOL p2, BOOL p3)`
#[doc(alias = "SET_PED_CURRENT_WEAPON_VISIBLE")]
#[doc(alias = "SetPedCurrentWeaponVisible")]
#[inline]
pub fn set_ped_current_weapon_visible(p0: Entity, p1: bool, p2: bool, p3: bool) {
    invoke(0x0212658FF8DA5B33, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::SET_PED_DROPS_INVENTORY_WEAPON` — Native ID `0xFF803F19DF75E777` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedDropsInventoryWeapon`
/// - C++ signature: `void SET_PED_DROPS_INVENTORY_WEAPON(Entity p0, Hash p1, Vector3 p2, BOOL p3)`
#[doc(alias = "SET_PED_DROPS_INVENTORY_WEAPON")]
#[doc(alias = "SetPedDropsInventoryWeapon")]
#[inline]
pub fn set_ped_drops_inventory_weapon(p0: Entity, p1: Hash, p2: Vector3, p3: bool) {
    invoke(0xFF803F19DF75E777, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::SET_PED_DROPS_WEAPONS_WHEN_DEAD` — Native ID `0xE2E62E57B89518D3` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetPedDropsWeaponsWhenDead`
/// - C++ signature: `void SET_PED_DROPS_WEAPONS_WHEN_DEAD(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_PED_DROPS_WEAPONS_WHEN_DEAD")]
#[doc(alias = "SetPedDropsWeaponsWhenDead")]
#[inline]
pub fn set_ped_drops_weapons_when_dead(p0: Entity, p1: i32, p2: bool) {
    invoke(0xE2E62E57B89518D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::SET_PED_INFINITE_AMMO_CLIP` — Native ID `0x494358BE0455E1F9` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedInfiniteAmmoClip`
/// - C++ signature: `void SET_PED_INFINITE_AMMO_CLIP(Entity p0, BOOL p1)`
#[doc(alias = "SET_PED_INFINITE_AMMO_CLIP")]
#[doc(alias = "SetPedInfiniteAmmoClip")]
#[inline]
pub fn set_ped_infinite_ammo_clip(p0: Entity, p1: bool) {
    invoke(0x494358BE0455E1F9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::VI_CREATE_WORLD_ITEM_ASYNC` — Native ID `0x369B62E9F091CA37` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViCreateWorldItemAsync`
/// - C++ signature: `Any VI_CREATE_WORLD_ITEM_ASYNC(Any p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, Any p13, Any p14, Any p15, Any p16, Any p17, Any p18, int p19)`
#[doc(alias = "VI_CREATE_WORLD_ITEM_ASYNC")]
#[doc(alias = "ViCreateWorldItemAsync")]
#[inline]
pub fn vi_create_world_item_async(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: Any, p14: Any, p15: Any, p16: Any, p17: Any, p18: Any, p19: i32) -> Any {
    invoke(0x369B62E9F091CA37, |args| {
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

/// `WEAPON::VI_GIVE_ITEM_TO_PED_ASYNC` — Native ID `0xF6B90B9A3B4F8493` (`inferred-medium`).
///
/// - FiveM Lua alias: `ViGiveItemToPedAsync`
/// - C++ signature: `Any VI_GIVE_ITEM_TO_PED_ASYNC(Entity p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, int p8)`
#[doc(alias = "VI_GIVE_ITEM_TO_PED_ASYNC")]
#[doc(alias = "ViGiveItemToPedAsync")]
#[inline]
pub fn vi_give_item_to_ped_async(p0: Entity, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: i32) -> Any {
    invoke(0xF6B90B9A3B4F8493, |args| {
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

/// `WEAPON::_0x0BBE7D0D80981DB3` — Native ID `0x0BBE7D0D80981DB3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0BBE7D0D80981DB3`
/// - C++ signature: `BOOL _0x0BBE7D0D80981DB3(Entity p0, int p1)`
#[doc(alias = "_0x0BBE7D0D80981DB3")]
#[doc(alias = "N_0x0BBE7D0D80981DB3")]
#[inline]
pub fn _0x0bbe7d0d80981db3(p0: Entity, p1: i32) -> bool {
    invoke(0x0BBE7D0D80981DB3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_0x0D4F891477B49152` — Native ID `0x0D4F891477B49152` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0D4F891477B49152`
/// - C++ signature: `BOOL _0x0D4F891477B49152(int p0)`
#[doc(alias = "_0x0D4F891477B49152")]
#[doc(alias = "N_0x0D4F891477B49152")]
#[inline]
pub fn _0x0d4f891477b49152(p0: i32) -> bool {
    invoke(0x0D4F891477B49152, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0x0F57373710CB6546` — Native ID `0x0F57373710CB6546` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0F57373710CB6546`
/// - C++ signature: `BOOL _0x0F57373710CB6546(int p0)`
#[doc(alias = "_0x0F57373710CB6546")]
#[doc(alias = "N_0x0F57373710CB6546")]
#[inline]
pub fn _0x0f57373710cb6546(p0: i32) -> bool {
    invoke(0x0F57373710CB6546, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0x1ACCEB7BC3D619F5` — Native ID `0x1ACCEB7BC3D619F5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1ACCEB7BC3D619F5`
/// - C++ signature: `void _0x1ACCEB7BC3D619F5(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x1ACCEB7BC3D619F5")]
#[doc(alias = "N_0x1ACCEB7BC3D619F5")]
#[inline]
pub fn _0x1acceb7bc3d619f5(p0: Entity, p1: bool, p2: bool) {
    invoke(0x1ACCEB7BC3D619F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::_0x1DCC2C16FEAFF6BF` — Native ID `0x1DCC2C16FEAFF6BF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1DCC2C16FEAFF6BF`
/// - C++ signature: `BOOL _0x1DCC2C16FEAFF6BF(Entity p0, int p1)`
#[doc(alias = "_0x1DCC2C16FEAFF6BF")]
#[doc(alias = "N_0x1DCC2C16FEAFF6BF")]
#[inline]
pub fn _0x1dcc2c16feaff6bf(p0: Entity, p1: i32) -> bool {
    invoke(0x1DCC2C16FEAFF6BF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_0x23E46AC6F4B2895F` — Native ID `0x23E46AC6F4B2895F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x23E46AC6F4B2895F`
/// - C++ signature: `BOOL _0x23E46AC6F4B2895F(int p0)`
#[doc(alias = "_0x23E46AC6F4B2895F")]
#[doc(alias = "N_0x23E46AC6F4B2895F")]
#[inline]
pub fn _0x23e46ac6f4b2895f(p0: i32) -> bool {
    invoke(0x23E46AC6F4B2895F, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0x265C17461535BA26` — Native ID `0x265C17461535BA26` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x265C17461535BA26`
/// - C++ signature: `BOOL _0x265C17461535BA26(int p0)`
#[doc(alias = "_0x265C17461535BA26")]
#[doc(alias = "N_0x265C17461535BA26")]
#[inline]
pub fn _0x265c17461535ba26(p0: i32) -> bool {
    invoke(0x265C17461535BA26, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0x293DE5FCF74F740B` — Native ID `0x293DE5FCF74F740B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x293DE5FCF74F740B`
/// - C++ signature: `void _0x293DE5FCF74F740B(Entity p0, BOOL p1, Hash p2)`
#[doc(alias = "_0x293DE5FCF74F740B")]
#[doc(alias = "N_0x293DE5FCF74F740B")]
#[inline]
pub fn _0x293de5fcf74f740b(p0: Entity, p1: bool, p2: Hash) {
    invoke(0x293DE5FCF74F740B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::_0x2B04D92D74EB602D` — Native ID `0x2B04D92D74EB602D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2B04D92D74EB602D`
/// - C++ signature: `void _0x2B04D92D74EB602D(Entity p0, BOOL p1)`
#[doc(alias = "_0x2B04D92D74EB602D")]
#[doc(alias = "N_0x2B04D92D74EB602D")]
#[inline]
pub fn _0x2b04d92d74eb602d(p0: Entity, p1: bool) {
    invoke(0x2B04D92D74EB602D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_0x2D1DB6A23A7663B3` — Native ID `0x2D1DB6A23A7663B3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2D1DB6A23A7663B3`
/// - C++ signature: `void _0x2D1DB6A23A7663B3(Entity p0)`
#[doc(alias = "_0x2D1DB6A23A7663B3")]
#[doc(alias = "N_0x2D1DB6A23A7663B3")]
#[inline]
pub fn _0x2d1db6a23a7663b3(p0: Entity) {
    invoke(0x2D1DB6A23A7663B3, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0x5BA70317CD6A8746` — Native ID `0x5BA70317CD6A8746` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5BA70317CD6A8746`
/// - C++ signature: `void _0x5BA70317CD6A8746(Entity p0, Any p1, Hash p2, BOOL p3, BOOL p4)`
#[doc(alias = "_0x5BA70317CD6A8746")]
#[doc(alias = "N_0x5BA70317CD6A8746")]
#[inline]
pub fn _0x5ba70317cd6a8746(p0: Entity, p1: Any, p2: Hash, p3: bool, p4: bool) {
    invoke(0x5BA70317CD6A8746, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `WEAPON::_0x62B352DAB29E44CC` — Native ID `0x62B352DAB29E44CC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x62B352DAB29E44CC`
/// - C++ signature: `BOOL _0x62B352DAB29E44CC(int p0)`
#[doc(alias = "_0x62B352DAB29E44CC")]
#[doc(alias = "N_0x62B352DAB29E44CC")]
#[inline]
pub fn _0x62b352dab29e44cc(p0: i32) -> bool {
    invoke(0x62B352DAB29E44CC, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0x74A4D9418BADF123` — Native ID `0x74A4D9418BADF123` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x74A4D9418BADF123`
/// - C++ signature: `void _0x74A4D9418BADF123(Entity p0, BOOL p1)`
#[doc(alias = "_0x74A4D9418BADF123")]
#[doc(alias = "N_0x74A4D9418BADF123")]
#[inline]
pub fn _0x74a4d9418badf123(p0: Entity, p1: bool) {
    invoke(0x74A4D9418BADF123, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_0x857FC6ADF8EBF50C` — Native ID `0x857FC6ADF8EBF50C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x857FC6ADF8EBF50C`
/// - C++ signature: `Entity _0x857FC6ADF8EBF50C(Entity p0, Any p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x857FC6ADF8EBF50C")]
#[doc(alias = "N_0x857FC6ADF8EBF50C")]
#[inline]
pub fn _0x857fc6adf8ebf50c(p0: Entity, p1: Any, p2: bool, p3: bool) -> Entity {
    invoke(0x857FC6ADF8EBF50C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::_0x86E1DE5EAF482B6F` — Native ID `0x86E1DE5EAF482B6F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x86E1DE5EAF482B6F`
/// - C++ signature: `BOOL _0x86E1DE5EAF482B6F(int p0)`
#[doc(alias = "_0x86E1DE5EAF482B6F")]
#[doc(alias = "N_0x86E1DE5EAF482B6F")]
#[inline]
pub fn _0x86e1de5eaf482b6f(p0: i32) -> bool {
    invoke(0x86E1DE5EAF482B6F, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xA3A19F618E10F58D` — Native ID `0xA3A19F618E10F58D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA3A19F618E10F58D`
/// - C++ signature: `BOOL _0xA3A19F618E10F58D(int p0)`
#[doc(alias = "_0xA3A19F618E10F58D")]
#[doc(alias = "N_0xA3A19F618E10F58D")]
#[inline]
pub fn _0xa3a19f618e10f58d(p0: i32) -> bool {
    invoke(0xA3A19F618E10F58D, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xB83C8C83636098C5` — Native ID `0xB83C8C83636098C5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB83C8C83636098C5`
/// - C++ signature: `BOOL _0xB83C8C83636098C5(int p0)`
#[doc(alias = "_0xB83C8C83636098C5")]
#[doc(alias = "N_0xB83C8C83636098C5")]
#[inline]
pub fn _0xb83c8c83636098c5(p0: i32) -> bool {
    invoke(0xB83C8C83636098C5, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xB97496400434A90C` — Native ID `0xB97496400434A90C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB97496400434A90C`
/// - C++ signature: `void _0xB97496400434A90C(Entity p0, BOOL p1)`
#[doc(alias = "_0xB97496400434A90C")]
#[doc(alias = "N_0xB97496400434A90C")]
#[inline]
pub fn _0xb97496400434a90c(p0: Entity, p1: bool) {
    invoke(0xB97496400434A90C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_0xC0BFA362BBC41735` — Native ID `0xC0BFA362BBC41735` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC0BFA362BBC41735`
/// - C++ signature: `BOOL _0xC0BFA362BBC41735(int p0)`
#[doc(alias = "_0xC0BFA362BBC41735")]
#[doc(alias = "N_0xC0BFA362BBC41735")]
#[inline]
pub fn _0xc0bfa362bbc41735(p0: i32) -> bool {
    invoke(0xC0BFA362BBC41735, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xC498B5E24B6DE1D7` — Native ID `0xC498B5E24B6DE1D7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC498B5E24B6DE1D7`
/// - C++ signature: `BOOL _0xC498B5E24B6DE1D7(Entity p0, Any p1)`
#[doc(alias = "_0xC498B5E24B6DE1D7")]
#[doc(alias = "N_0xC498B5E24B6DE1D7")]
#[inline]
pub fn _0xc498b5e24b6de1d7(p0: Entity, p1: Any) -> bool {
    invoke(0xC498B5E24B6DE1D7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_0xC6F47CEF4B193234` — Native ID `0xC6F47CEF4B193234` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC6F47CEF4B193234`
/// - C++ signature: `BOOL _0xC6F47CEF4B193234(int p0)`
#[doc(alias = "_0xC6F47CEF4B193234")]
#[doc(alias = "N_0xC6F47CEF4B193234")]
#[inline]
pub fn _0xc6f47cef4b193234(p0: i32) -> bool {
    invoke(0xC6F47CEF4B193234, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xC76FC0DF746C020C` — Native ID `0xC76FC0DF746C020C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC76FC0DF746C020C`
/// - C++ signature: `BOOL _0xC76FC0DF746C020C(int p0)`
#[doc(alias = "_0xC76FC0DF746C020C")]
#[doc(alias = "N_0xC76FC0DF746C020C")]
#[inline]
pub fn _0xc76fc0df746c020c(p0: i32) -> bool {
    invoke(0xC76FC0DF746C020C, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xD1DAA875D0BA4118` — Native ID `0xD1DAA875D0BA4118` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD1DAA875D0BA4118`
/// - C++ signature: `BOOL _0xD1DAA875D0BA4118(int p0)`
#[doc(alias = "_0xD1DAA875D0BA4118")]
#[doc(alias = "N_0xD1DAA875D0BA4118")]
#[inline]
pub fn _0xd1daa875d0ba4118(p0: i32) -> bool {
    invoke(0xD1DAA875D0BA4118, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xDC355DE13BB7DFB8` — Native ID `0xDC355DE13BB7DFB8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDC355DE13BB7DFB8`
/// - C++ signature: `BOOL _0xDC355DE13BB7DFB8(int p0)`
#[doc(alias = "_0xDC355DE13BB7DFB8")]
#[doc(alias = "N_0xDC355DE13BB7DFB8")]
#[inline]
pub fn _0xdc355de13bb7dfb8(p0: i32) -> bool {
    invoke(0xDC355DE13BB7DFB8, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xDCA728E5A6798C28` — Native ID `0xDCA728E5A6798C28` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDCA728E5A6798C28`
/// - C++ signature: `BOOL _0xDCA728E5A6798C28(int p0)`
#[doc(alias = "_0xDCA728E5A6798C28")]
#[doc(alias = "N_0xDCA728E5A6798C28")]
#[inline]
pub fn _0xdca728e5a6798c28(p0: i32) -> bool {
    invoke(0xDCA728E5A6798C28, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xF73BB8B4588F1292` — Native ID `0xF73BB8B4588F1292` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF73BB8B4588F1292`
/// - C++ signature: `BOOL _0xF73BB8B4588F1292(Entity p0)`
#[doc(alias = "_0xF73BB8B4588F1292")]
#[doc(alias = "N_0xF73BB8B4588F1292")]
#[inline]
pub fn _0xf73bb8b4588f1292(p0: Entity) -> bool {
    invoke(0xF73BB8B4588F1292, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_0xF7B925104D03C73F` — Native ID `0xF7B925104D03C73F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF7B925104D03C73F`
/// - C++ signature: `BOOL _0xF7B925104D03C73F(Entity p0, int p1)`
#[doc(alias = "_0xF7B925104D03C73F")]
#[doc(alias = "N_0xF7B925104D03C73F")]
#[inline]
pub fn _0xf7b925104d03c73f(p0: Entity, p1: i32) -> bool {
    invoke(0xF7B925104D03C73F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_0xFE84299D7CB33EB1` — Native ID `0xFE84299D7CB33EB1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFE84299D7CB33EB1`
/// - C++ signature: `BOOL _0xFE84299D7CB33EB1(int p0)`
#[doc(alias = "_0xFE84299D7CB33EB1")]
#[doc(alias = "N_0xFE84299D7CB33EB1")]
#[inline]
pub fn _0xfe84299d7cb33eb1(p0: i32) -> bool {
    invoke(0xFE84299D7CB33EB1, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_GET_AMMO_IN_CLIP_BY_INVENTORY_UID` — Native ID `0x767F0AE99870FF7A` (`guide`).
///
/// - FiveM Lua alias: `_GetAmmoInClipByInventoryUid`
/// - C++ signature: `BOOL _GET_AMMO_IN_CLIP_BY_INVENTORY_UID(Entity p0, Any p1, Any p2)`
#[doc(alias = "_GET_AMMO_IN_CLIP_BY_INVENTORY_UID")]
#[doc(alias = "_GetAmmoInClipByInventoryUid")]
#[inline]
pub fn _get_ammo_in_clip_by_inventory_uid(p0: Entity, p1: Any, p2: Any) -> bool {
    invoke(0x767F0AE99870FF7A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::_GET_AMMO_IN_PED_WEAPON_FROM_GUID` — Native ID `0xDE0AE69BB7DC0EC5` (`guide`).
///
/// - FiveM Lua alias: `_GetAmmoInPedWeaponFromGuid`
/// - C++ signature: `int _GET_AMMO_IN_PED_WEAPON_FROM_GUID(Entity p0, Any p1)`
#[doc(alias = "_GET_AMMO_IN_PED_WEAPON_FROM_GUID")]
#[doc(alias = "_GetAmmoInPedWeaponFromGuid")]
#[inline]
pub fn _get_ammo_in_ped_weapon_from_guid(p0: Entity, p1: Any) -> i32 {
    invoke(0xDE0AE69BB7DC0EC5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_GET_AMMO_RECOMMENDED_TYPE_FOR_WEAPON` — Native ID `0x70CEED7D1368EFE5` (`guide`).
///
/// - FiveM Lua alias: `_GetAmmoRecommendedTypeForWeapon`
/// - C++ signature: `Hash _GET_AMMO_RECOMMENDED_TYPE_FOR_WEAPON(Hash p0)`
#[doc(alias = "_GET_AMMO_RECOMMENDED_TYPE_FOR_WEAPON")]
#[doc(alias = "_GetAmmoRecommendedTypeForWeapon")]
#[inline]
pub fn _get_ammo_recommended_type_for_weapon(p0: Hash) -> Hash {
    invoke(0x70CEED7D1368EFE5, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_GET_BEST_PED_WEAPON_IN_GROUP` — Native ID `0x6718391760986D62` (`guide`).
///
/// - FiveM Lua alias: `_GetBestPedWeaponInGroup`
/// - C++ signature: `Hash _GET_BEST_PED_WEAPON_IN_GROUP(Entity p0, Hash p1, BOOL p2, BOOL p3)`
#[doc(alias = "_GET_BEST_PED_WEAPON_IN_GROUP")]
#[doc(alias = "_GetBestPedWeaponInGroup")]
#[inline]
pub fn _get_best_ped_weapon_in_group(p0: Entity, p1: Hash, p2: bool, p3: bool) -> Hash {
    invoke(0x6718391760986D62, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::_GET_BEST_PED_WEAPON_IN_INVENTORY` — Native ID `0xEB3717478467AFF9` (`guide`).
///
/// - FiveM Lua alias: `_GetBestPedWeaponInInventory`
/// - C++ signature: `void _GET_BEST_PED_WEAPON_IN_INVENTORY(Entity p0, BOOL p1, Any p2, BOOL p3)`
#[doc(alias = "_GET_BEST_PED_WEAPON_IN_INVENTORY")]
#[doc(alias = "_GetBestPedWeaponInInventory")]
#[inline]
pub fn _get_best_ped_weapon_in_inventory(p0: Entity, p1: bool, p2: Any, p3: bool) {
    invoke(0xEB3717478467AFF9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `WEAPON::_GET_CURRENT_AMMO_TYPE_FROM_GUID` — Native ID `0xA9A929595062E985` (`guide`).
///
/// - FiveM Lua alias: `_GetCurrentAmmoTypeFromGuid`
/// - C++ signature: `Hash _GET_CURRENT_AMMO_TYPE_FROM_GUID(Entity p0, Any p1)`
#[doc(alias = "_GET_CURRENT_AMMO_TYPE_FROM_GUID")]
#[doc(alias = "_GetCurrentAmmoTypeFromGuid")]
#[inline]
pub fn _get_current_ammo_type_from_guid(p0: Entity, p1: Any) -> Hash {
    invoke(0xA9A929595062E985, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_GET_CURRENT_PED_WEAPON_AMMO_TYPE` — Native ID `0xCAA011EC8184E65B` (`guide`).
///
/// - FiveM Lua alias: `_GetCurrentPedWeaponAmmoType`
/// - C++ signature: `Hash _GET_CURRENT_PED_WEAPON_AMMO_TYPE(Entity p0, Entity p1)`
#[doc(alias = "_GET_CURRENT_PED_WEAPON_AMMO_TYPE")]
#[doc(alias = "_GetCurrentPedWeaponAmmoType")]
#[inline]
pub fn _get_current_ped_weapon_ammo_type(p0: Entity, p1: Entity) -> Hash {
    invoke(0xCAA011EC8184E65B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `WEAPON::_GET_DEFAULT_UNARMED_WEAPON_HASH` — Native ID `0x12D191DEF700EF66` (`guide`).
///
/// - FiveM Lua alias: `_GetDefaultUnarmedWeaponHash`
/// - C++ signature: `Hash _GET_DEFAULT_UNARMED_WEAPON_HASH(Entity p0)`
#[doc(alias = "_GET_DEFAULT_UNARMED_WEAPON_HASH")]
#[doc(alias = "_GetDefaultUnarmedWeaponHash")]
#[inline]
pub fn _get_default_unarmed_weapon_hash(p0: Entity) -> Hash {
    invoke(0x12D191DEF700EF66, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_GET_PED_CURRENT_HELD_WEAPON` — Native ID `0xA8FED2547BDA3A0F` (`guide`).
///
/// - FiveM Lua alias: `_GetPedCurrentHeldWeapon`
/// - C++ signature: `Hash _GET_PED_CURRENT_HELD_WEAPON(Entity p0)`
#[doc(alias = "_GET_PED_CURRENT_HELD_WEAPON")]
#[doc(alias = "_GetPedCurrentHeldWeapon")]
#[inline]
pub fn _get_ped_current_held_weapon(p0: Entity) -> Hash {
    invoke(0xA8FED2547BDA3A0F, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_GIVE_WEAPON_COLLECTION_TO_PED` — Native ID `0x338DA2FB7665FB50` (`guide`).
///
/// - FiveM Lua alias: `_GiveWeaponCollectionToPed`
/// - C++ signature: `void _GIVE_WEAPON_COLLECTION_TO_PED(Entity p0, Hash p1, Hash p2)`
#[doc(alias = "_GIVE_WEAPON_COLLECTION_TO_PED")]
#[doc(alias = "_GiveWeaponCollectionToPed")]
#[inline]
pub fn _give_weapon_collection_to_ped(p0: Entity, p1: Hash, p2: Hash) {
    invoke(0x338DA2FB7665FB50, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::_HIDE_PED_WEAPONS` — Native ID `0x21C39C1303337791` (`guide`).
///
/// - FiveM Lua alias: `_HidePedWeapons`
/// - C++ signature: `void _HIDE_PED_WEAPONS(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_HIDE_PED_WEAPONS")]
#[doc(alias = "_HidePedWeapons")]
#[inline]
pub fn _hide_ped_weapons(p0: Entity, p1: i32, p2: bool) {
    invoke(0x21C39C1303337791, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::_IS_PED_CURRENT_WEAPON_HOLSTERED` — Native ID `0x272EFAD142263DCA` (`guide`).
///
/// - FiveM Lua alias: `_IsPedCurrentWeaponHolstered`
/// - C++ signature: `BOOL _IS_PED_CURRENT_WEAPON_HOLSTERED(Entity p0)`
#[doc(alias = "_IS_PED_CURRENT_WEAPON_HOLSTERED")]
#[doc(alias = "_IsPedCurrentWeaponHolstered")]
#[inline]
pub fn _is_ped_current_weapon_holstered(p0: Entity) -> bool {
    invoke(0x272EFAD142263DCA, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_BINOCULARS` — Native ID `0x895EAD2037ACDCF1` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponBinoculars`
/// - C++ signature: `BOOL _IS_WEAPON_BINOCULARS(Hash p0)`
#[doc(alias = "_IS_WEAPON_BINOCULARS")]
#[doc(alias = "_IsWeaponBinoculars")]
#[inline]
pub fn _is_weapon_binoculars(p0: Hash) -> bool {
    invoke(0x895EAD2037ACDCF1, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_KIT` — Native ID `0x57AB07049545284F` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponKit`
/// - C++ signature: `BOOL _IS_WEAPON_KIT(Hash p0)`
#[doc(alias = "_IS_WEAPON_KIT")]
#[doc(alias = "_IsWeaponKit")]
#[inline]
pub fn _is_weapon_kit(p0: Hash) -> bool {
    invoke(0x57AB07049545284F, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_KIT_2` — Native ID `0x6B750F9DB61BFB7C` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponKit2`
/// - C++ signature: `BOOL _IS_WEAPON_KIT_2(Hash p0)`
#[doc(alias = "_IS_WEAPON_KIT_2")]
#[doc(alias = "_IsWeaponKit2")]
#[inline]
pub fn _is_weapon_kit_2(p0: Hash) -> bool {
    invoke(0x6B750F9DB61BFB7C, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_KNIFE` — Native ID `0x936EE6A686D1C108` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponKnife`
/// - C++ signature: `BOOL _IS_WEAPON_KNIFE(Hash p0)`
#[doc(alias = "_IS_WEAPON_KNIFE")]
#[doc(alias = "_IsWeaponKnife")]
#[inline]
pub fn _is_weapon_knife(p0: Hash) -> bool {
    invoke(0x936EE6A686D1C108, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_ONE_HANDED` — Native ID `0x478505F826AA011B` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponOneHanded`
/// - C++ signature: `BOOL _IS_WEAPON_ONE_HANDED(Hash p0)`
#[doc(alias = "_IS_WEAPON_ONE_HANDED")]
#[doc(alias = "_IsWeaponOneHanded")]
#[inline]
pub fn _is_weapon_one_handed(p0: Hash) -> bool {
    invoke(0x478505F826AA011B, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_SILENT` — Native ID `0xF5C837D4A7F62435` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponSilent`
/// - C++ signature: `BOOL _IS_WEAPON_SILENT(Hash p0)`
#[doc(alias = "_IS_WEAPON_SILENT")]
#[doc(alias = "_IsWeaponSilent")]
#[inline]
pub fn _is_weapon_silent(p0: Hash) -> bool {
    invoke(0xF5C837D4A7F62435, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_SNIPER` — Native ID `0x7BFB8D1A95299AB7` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponSniper`
/// - C++ signature: `BOOL _IS_WEAPON_SNIPER(Hash p0)`
#[doc(alias = "_IS_WEAPON_SNIPER")]
#[doc(alias = "_IsWeaponSniper")]
#[inline]
pub fn _is_weapon_sniper(p0: Hash) -> bool {
    invoke(0x7BFB8D1A95299AB7, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_THROWABLE` — Native ID `0xED257DEECF183E94` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponThrowable`
/// - C++ signature: `BOOL _IS_WEAPON_THROWABLE(Hash p0)`
#[doc(alias = "_IS_WEAPON_THROWABLE")]
#[doc(alias = "_IsWeaponThrowable")]
#[inline]
pub fn _is_weapon_throwable(p0: Hash) -> bool {
    invoke(0xED257DEECF183E94, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_IS_WEAPON_TWO_HANDED` — Native ID `0x130C62FEFAA9162D` (`guide`).
///
/// - FiveM Lua alias: `_IsWeaponTwoHanded`
/// - C++ signature: `BOOL _IS_WEAPON_TWO_HANDED(Hash p0)`
#[doc(alias = "_IS_WEAPON_TWO_HANDED")]
#[doc(alias = "_IsWeaponTwoHanded")]
#[inline]
pub fn _is_weapon_two_handed(p0: Hash) -> bool {
    invoke(0x130C62FEFAA9162D, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_REFILL_AMMO_IN_CURRENT_PED_WEAPON` — Native ID `0x543FAA0BF5D54848` (`guide`).
///
/// - FiveM Lua alias: `_RefillAmmoInCurrentPedWeapon`
/// - C++ signature: `BOOL _REFILL_AMMO_IN_CURRENT_PED_WEAPON(Entity p0)`
#[doc(alias = "_REFILL_AMMO_IN_CURRENT_PED_WEAPON")]
#[doc(alias = "_RefillAmmoInCurrentPedWeapon")]
#[inline]
pub fn _refill_ammo_in_current_ped_weapon(p0: Entity) -> bool {
    invoke(0x543FAA0BF5D54848, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_REMOVE_ALL_PED_AMMO` — Native ID `0x14344DEBE47C3F21` (`guide`).
///
/// - FiveM Lua alias: `_RemoveAllPedAmmo`
/// - C++ signature: `void _REMOVE_ALL_PED_AMMO(Entity p0)`
#[doc(alias = "_REMOVE_ALL_PED_AMMO")]
#[doc(alias = "_RemoveAllPedAmmo")]
#[inline]
pub fn _remove_all_ped_ammo(p0: Entity) {
    invoke(0x14344DEBE47C3F21, |args| {
        push_arg(args, &p0);
    })
}

/// `WEAPON::_REMOVE_WEAPON_FROM_PED_BY_GUID` — Native ID `0x6E7EEB7AAE3C48EA` (`guide`).
///
/// - FiveM Lua alias: `_RemoveWeaponFromPedByGuid`
/// - C++ signature: `int _REMOVE_WEAPON_FROM_PED_BY_GUID(Entity p0, Any p1, Hash p2)`
#[doc(alias = "_REMOVE_WEAPON_FROM_PED_BY_GUID")]
#[doc(alias = "_RemoveWeaponFromPedByGuid")]
#[inline]
pub fn _remove_weapon_from_ped_by_guid(p0: Entity, p1: Any, p2: Hash) -> i32 {
    invoke(0x6E7EEB7AAE3C48EA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::_SET_AMMO_TYPE_FOR_PED_WEAPON` — Native ID `0xADC7CC1D3363BC6C` (`guide`).
///
/// - FiveM Lua alias: `_SetAmmoTypeForPedWeapon`
/// - C++ signature: `void _SET_AMMO_TYPE_FOR_PED_WEAPON(Entity p0, Hash p1, Hash p2)`
#[doc(alias = "_SET_AMMO_TYPE_FOR_PED_WEAPON")]
#[doc(alias = "_SetAmmoTypeForPedWeapon")]
#[inline]
pub fn _set_ammo_type_for_ped_weapon(p0: Entity, p1: Hash, p2: Hash) {
    invoke(0xADC7CC1D3363BC6C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `WEAPON::_SET_PED_WEAPON_ATTACH_POINT_VISIBILITY` — Native ID `0xA3F368F3981DE533` (`guide`).
///
/// - FiveM Lua alias: `_SetPedWeaponAttachPointVisibility`
/// - C++ signature: `void _SET_PED_WEAPON_ATTACH_POINT_VISIBILITY(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_SET_PED_WEAPON_ATTACH_POINT_VISIBILITY")]
#[doc(alias = "_SetPedWeaponAttachPointVisibility")]
#[inline]
pub fn _set_ped_weapon_attach_point_visibility(p0: Entity, p1: i32, p2: bool) {
    invoke(0xA3F368F3981DE533, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
