//! GTA VI `STREAMING` native functions (76 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `STREAMING::CLEAR_FOCUS` — Native ID `0x1B6C104179335083` (`corroborated`).
///
/// - FiveM Lua alias: `ClearFocus`
/// - C++ signature: `void CLEAR_FOCUS()`
#[doc(alias = "CLEAR_FOCUS")]
#[doc(alias = "ClearFocus")]
#[inline]
pub fn clear_focus() {
    invoke(0x1B6C104179335083, |_| {})
}

/// `STREAMING::CLEAR_HD_AREA` — Native ID `0xB1AD8D7227C4DDBC` (`corroborated`).
///
/// - FiveM Lua alias: `ClearHdArea`
/// - C++ signature: `void CLEAR_HD_AREA()`
#[doc(alias = "CLEAR_HD_AREA")]
#[doc(alias = "ClearHdArea")]
#[inline]
pub fn clear_hd_area() {
    invoke(0xB1AD8D7227C4DDBC, |_| {})
}

/// `STREAMING::DOES_ANIM_DICT_EXIST` — Native ID `0xF280EAF2AC80BB34` (`corroborated`).
///
/// - FiveM Lua alias: `DoesAnimDictExist`
/// - C++ signature: `BOOL DOES_ANIM_DICT_EXIST(int p0)`
#[doc(alias = "DOES_ANIM_DICT_EXIST")]
#[doc(alias = "DoesAnimDictExist")]
#[inline]
pub fn does_anim_dict_exist(p0: i32) -> bool {
    invoke(0xF280EAF2AC80BB34, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::GET_NUMBER_OF_STREAMING_REQUESTS` — Native ID `0x5E5F5D677AF55278` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetNumberOfStreamingRequests`
/// - C++ signature: `Hash GET_NUMBER_OF_STREAMING_REQUESTS()`
#[doc(alias = "GET_NUMBER_OF_STREAMING_REQUESTS")]
#[doc(alias = "GetNumberOfStreamingRequests")]
#[inline]
pub fn get_number_of_streaming_requests() -> Hash {
    invoke(0x5E5F5D677AF55278, |_| {})
}

/// `STREAMING::HAS_ANIM_DICT_LOADED` — Native ID `0xFF64BF35D8009017` (`corroborated`).
///
/// - FiveM Lua alias: `HasAnimDictLoaded`
/// - C++ signature: `BOOL HAS_ANIM_DICT_LOADED(int p0)`
#[doc(alias = "HAS_ANIM_DICT_LOADED")]
#[doc(alias = "HasAnimDictLoaded")]
#[inline]
pub fn has_anim_dict_loaded(p0: i32) -> bool {
    invoke(0xFF64BF35D8009017, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::HAS_ANIM_SET_LOADED` — Native ID `0xAA54B6477A470FBA` (`inferred-medium`).
///
/// - FiveM Lua alias: `HasAnimSetLoaded`
/// - C++ signature: `BOOL HAS_ANIM_SET_LOADED(int p0)`
#[doc(alias = "HAS_ANIM_SET_LOADED")]
#[doc(alias = "HasAnimSetLoaded")]
#[inline]
pub fn has_anim_set_loaded(p0: i32) -> bool {
    invoke(0xAA54B6477A470FBA, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::HAS_CLIP_SET_LOADED` — Native ID `0x25E33C4DE0DC2949` (`corroborated`).
///
/// - FiveM Lua alias: `HasClipSetLoaded`
/// - C++ signature: `BOOL HAS_CLIP_SET_LOADED(int p0)`
#[doc(alias = "HAS_CLIP_SET_LOADED")]
#[doc(alias = "HasClipSetLoaded")]
#[inline]
pub fn has_clip_set_loaded(p0: i32) -> bool {
    invoke(0x25E33C4DE0DC2949, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::HAS_COLLISION_FOR_MODEL_LOADED` — Native ID `0xAF22F749C8DEC91C` (`inferred-medium`).
///
/// - FiveM Lua alias: `HasCollisionForModelLoaded`
/// - C++ signature: `BOOL HAS_COLLISION_FOR_MODEL_LOADED(Hash p0, Entity p1)`
#[doc(alias = "HAS_COLLISION_FOR_MODEL_LOADED")]
#[doc(alias = "HasCollisionForModelLoaded")]
#[inline]
pub fn has_collision_for_model_loaded(p0: Hash, p1: Entity) -> bool {
    invoke(0xAF22F749C8DEC91C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::HAS_MODEL_LOADED` — Native ID `0x622A2E49ED7C4747` (`corroborated`).
///
/// - FiveM Lua alias: `HasModelLoaded`
/// - C++ signature: `BOOL HAS_MODEL_LOADED(Hash p0)`
#[doc(alias = "HAS_MODEL_LOADED")]
#[doc(alias = "HasModelLoaded")]
#[inline]
pub fn has_model_loaded(p0: Hash) -> bool {
    invoke(0x622A2E49ED7C4747, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::HAS_NAMED_PTFX_ASSET_LOADED` — Native ID `0x6EC70A299A448D0D` (`corroborated`).
///
/// - FiveM Lua alias: `HasNamedPtfxAssetLoaded`
/// - C++ signature: `BOOL HAS_NAMED_PTFX_ASSET_LOADED(Hash p0)`
#[doc(alias = "HAS_NAMED_PTFX_ASSET_LOADED")]
#[doc(alias = "HasNamedPtfxAssetLoaded")]
#[inline]
pub fn has_named_ptfx_asset_loaded(p0: Hash) -> bool {
    invoke(0x6EC70A299A448D0D, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::IPL_GROUP_SWAP_IS_ACTIVE` — Native ID `0x0F62045B14D3B3B1` (`inferred-medium`).
///
/// - FiveM Lua alias: `IplGroupSwapIsActive`
/// - C++ signature: `BOOL IPL_GROUP_SWAP_IS_ACTIVE()`
#[doc(alias = "IPL_GROUP_SWAP_IS_ACTIVE")]
#[doc(alias = "IplGroupSwapIsActive")]
#[inline]
pub fn ipl_group_swap_is_active() -> bool {
    invoke(0x0F62045B14D3B3B1, |_| {})
}

/// `STREAMING::IS_IPL_ACTIVE_HASH` — Native ID `0xEF42C48328864646` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsIplActiveHash`
/// - C++ signature: `BOOL IS_IPL_ACTIVE_HASH(Any p0)`
#[doc(alias = "IS_IPL_ACTIVE_HASH")]
#[doc(alias = "IsIplActiveHash")]
#[inline]
pub fn is_ipl_active_hash(p0: Any) -> bool {
    invoke(0xEF42C48328864646, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::IS_LOAD_SCENE_ACTIVE` — Native ID `0x3888A0D530BA20AF` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsLoadSceneActive`
/// - C++ signature: `BOOL IS_LOAD_SCENE_ACTIVE()`
#[doc(alias = "IS_LOAD_SCENE_ACTIVE")]
#[doc(alias = "IsLoadSceneActive")]
#[inline]
pub fn is_load_scene_active() -> bool {
    invoke(0x3888A0D530BA20AF, |_| {})
}

/// `STREAMING::IS_LOAD_SCENE_LOADED` — Native ID `0xA3F8F868F6F608E4` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsLoadSceneLoaded`
/// - C++ signature: `BOOL IS_LOAD_SCENE_LOADED()`
#[doc(alias = "IS_LOAD_SCENE_LOADED")]
#[doc(alias = "IsLoadSceneLoaded")]
#[inline]
pub fn is_load_scene_loaded() -> bool {
    invoke(0xA3F8F868F6F608E4, |_| {})
}

/// `STREAMING::IS_MODEL_A_PED` — Native ID `0x292E82253C0F6216` (`corroborated`).
///
/// - FiveM Lua alias: `IsModelAPed`
/// - C++ signature: `BOOL IS_MODEL_A_PED(Hash p0)`
#[doc(alias = "IS_MODEL_A_PED")]
#[doc(alias = "IsModelAPed")]
#[inline]
pub fn is_model_a_ped(p0: Hash) -> bool {
    invoke(0x292E82253C0F6216, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::IS_MODEL_A_VEHICLE` — Native ID `0xD21824F5CAB09D98` (`corroborated`).
///
/// - FiveM Lua alias: `IsModelAVehicle`
/// - C++ signature: `BOOL IS_MODEL_A_VEHICLE(Hash p0)`
#[doc(alias = "IS_MODEL_A_VEHICLE")]
#[doc(alias = "IsModelAVehicle")]
#[inline]
pub fn is_model_a_vehicle(p0: Hash) -> bool {
    invoke(0xD21824F5CAB09D98, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::IS_MODEL_IN_CDIMAGE` — Native ID `0x8E930071290C4928` (`corroborated`).
///
/// - FiveM Lua alias: `IsModelInCdimage`
/// - C++ signature: `BOOL IS_MODEL_IN_CDIMAGE(Hash p0)`
#[doc(alias = "IS_MODEL_IN_CDIMAGE")]
#[doc(alias = "IsModelInCdimage")]
#[inline]
pub fn is_model_in_cdimage(p0: Hash) -> bool {
    invoke(0x8E930071290C4928, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::IS_MODEL_VALID` — Native ID `0xF848F103C6D37271` (`corroborated`).
///
/// - FiveM Lua alias: `IsModelValid`
/// - C++ signature: `BOOL IS_MODEL_VALID(Hash p0)`
#[doc(alias = "IS_MODEL_VALID")]
#[doc(alias = "IsModelValid")]
#[inline]
pub fn is_model_valid(p0: Hash) -> bool {
    invoke(0xF848F103C6D37271, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS` — Native ID `0xAD6886E212DF34E0` (`corroborated`).
///
/// - FiveM Lua alias: `IsPlayerSwitchInProgress`
/// - C++ signature: `BOOL IS_PLAYER_SWITCH_IN_PROGRESS()`
#[doc(alias = "IS_PLAYER_SWITCH_IN_PROGRESS")]
#[doc(alias = "IsPlayerSwitchInProgress")]
#[inline]
pub fn is_player_switch_in_progress() -> bool {
    invoke(0xAD6886E212DF34E0, |_| {})
}

/// `STREAMING::NEW_LOAD_SCENE_START` — Native ID `0x1C49648FC78528B6` (`inferred-medium`).
///
/// - FiveM Lua alias: `NewLoadSceneStart`
/// - C++ signature: `BOOL NEW_LOAD_SCENE_START(Vector3 p0, Vector3 p1, float p2, int p3)`
#[doc(alias = "NEW_LOAD_SCENE_START")]
#[doc(alias = "NewLoadSceneStart")]
#[inline]
pub fn new_load_scene_start(p0: Vector3, p1: Vector3, p2: f32, p3: i32) -> bool {
    invoke(0x1C49648FC78528B6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `STREAMING::NEW_LOAD_SCENE_START_SPHERE` — Native ID `0x40D0E830AEC0755A` (`inferred-high`).
///
/// - FiveM Lua alias: `NewLoadSceneStartSphere`
/// - C++ signature: `BOOL NEW_LOAD_SCENE_START_SPHERE(Vector3 p0, float p1, int p2)`
#[doc(alias = "NEW_LOAD_SCENE_START_SPHERE")]
#[doc(alias = "NewLoadSceneStartSphere")]
#[inline]
pub fn new_load_scene_start_sphere(p0: Vector3, p1: f32, p2: i32) -> bool {
    invoke(0x40D0E830AEC0755A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `STREAMING::NEW_LOAD_SCENE_STOP` — Native ID `0x63C1863CA574FEE6` (`inferred-high`).
///
/// - FiveM Lua alias: `NewLoadSceneStop`
/// - C++ signature: `void NEW_LOAD_SCENE_STOP()`
#[doc(alias = "NEW_LOAD_SCENE_STOP")]
#[doc(alias = "NewLoadSceneStop")]
#[inline]
pub fn new_load_scene_stop() {
    invoke(0x63C1863CA574FEE6, |_| {})
}

/// `STREAMING::REMOVE_ANIM_DICT` — Native ID `0xAC5CC2B9B89CEBAF` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveAnimDict`
/// - C++ signature: `void REMOVE_ANIM_DICT(int p0)`
#[doc(alias = "REMOVE_ANIM_DICT")]
#[doc(alias = "RemoveAnimDict")]
#[inline]
pub fn remove_anim_dict(p0: i32) {
    invoke(0xAC5CC2B9B89CEBAF, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REMOVE_ANIM_SET` — Native ID `0x8FBDCB9F60CB7219` (`inferred-medium`).
///
/// - FiveM Lua alias: `RemoveAnimSet`
/// - C++ signature: `void REMOVE_ANIM_SET(int p0)`
#[doc(alias = "REMOVE_ANIM_SET")]
#[doc(alias = "RemoveAnimSet")]
#[inline]
pub fn remove_anim_set(p0: i32) {
    invoke(0x8FBDCB9F60CB7219, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REMOVE_CLIP_SET` — Native ID `0x1183290F7E805E4E` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveClipSet`
/// - C++ signature: `void REMOVE_CLIP_SET(int p0)`
#[doc(alias = "REMOVE_CLIP_SET")]
#[doc(alias = "RemoveClipSet")]
#[inline]
pub fn remove_clip_set(p0: i32) {
    invoke(0x1183290F7E805E4E, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REMOVE_IPL` — Native ID `0x4BFEB469A5C1A308` (`inferred-medium`).
///
/// - FiveM Lua alias: `RemoveIpl`
/// - C++ signature: `void REMOVE_IPL(Any p0)`
#[doc(alias = "REMOVE_IPL")]
#[doc(alias = "RemoveIpl")]
#[inline]
pub fn remove_ipl(p0: Any) {
    invoke(0x4BFEB469A5C1A308, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REMOVE_NAMED_PTFX_ASSET` — Native ID `0x61E37E5D0DF7997D` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveNamedPtfxAsset`
/// - C++ signature: `void REMOVE_NAMED_PTFX_ASSET(Hash p0)`
#[doc(alias = "REMOVE_NAMED_PTFX_ASSET")]
#[doc(alias = "RemoveNamedPtfxAsset")]
#[inline]
pub fn remove_named_ptfx_asset(p0: Hash) {
    invoke(0x61E37E5D0DF7997D, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REQUEST_ADDITIONAL_COLLISION_AT_COORD` — Native ID `0xAF2E76B07C5728E9` (`corroborated`).
///
/// - FiveM Lua alias: `RequestAdditionalCollisionAtCoord`
/// - C++ signature: `void REQUEST_ADDITIONAL_COLLISION_AT_COORD(Vector3 p0)`
#[doc(alias = "REQUEST_ADDITIONAL_COLLISION_AT_COORD")]
#[doc(alias = "RequestAdditionalCollisionAtCoord")]
#[inline]
pub fn request_additional_collision_at_coord(p0: Vector3) {
    invoke(0xAF2E76B07C5728E9, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REQUEST_ANIM_DICT` — Native ID `0xCDE06B4B579D5D52` (`corroborated`).
///
/// - FiveM Lua alias: `RequestAnimDict`
/// - C++ signature: `void REQUEST_ANIM_DICT(int p0)`
#[doc(alias = "REQUEST_ANIM_DICT")]
#[doc(alias = "RequestAnimDict")]
#[inline]
pub fn request_anim_dict(p0: i32) {
    invoke(0xCDE06B4B579D5D52, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REQUEST_CLIP_SET` — Native ID `0x857DFED91089EE4A` (`corroborated`).
///
/// - FiveM Lua alias: `RequestClipSet`
/// - C++ signature: `void REQUEST_CLIP_SET(int p0)`
#[doc(alias = "REQUEST_CLIP_SET")]
#[doc(alias = "RequestClipSet")]
#[inline]
pub fn request_clip_set(p0: i32) {
    invoke(0x857DFED91089EE4A, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REQUEST_COLLISION_AT_COORD` — Native ID `0x9D5FCC36F5C8DF0E` (`corroborated`).
///
/// - FiveM Lua alias: `RequestCollisionAtCoord`
/// - C++ signature: `void REQUEST_COLLISION_AT_COORD(Vector3 p0)`
#[doc(alias = "REQUEST_COLLISION_AT_COORD")]
#[doc(alias = "RequestCollisionAtCoord")]
#[inline]
pub fn request_collision_at_coord(p0: Vector3) {
    invoke(0x9D5FCC36F5C8DF0E, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REQUEST_COLLISION_FOR_MODEL` — Native ID `0x8C866061FC2240D2` (`inferred-medium`).
///
/// - FiveM Lua alias: `RequestCollisionForModel`
/// - C++ signature: `void REQUEST_COLLISION_FOR_MODEL(Hash p0)`
#[doc(alias = "REQUEST_COLLISION_FOR_MODEL")]
#[doc(alias = "RequestCollisionForModel")]
#[inline]
pub fn request_collision_for_model(p0: Hash) {
    invoke(0x8C866061FC2240D2, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REQUEST_IPL_HASH` — Native ID `0x85651925A68983A5` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `RequestIplHash`
/// - C++ signature: `void REQUEST_IPL_HASH(Hash p0)`
#[doc(alias = "REQUEST_IPL_HASH")]
#[doc(alias = "RequestIplHash")]
#[inline]
pub fn request_ipl_hash(p0: Hash) {
    invoke(0x85651925A68983A5, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::REQUEST_MODEL` — Native ID `0x9DB903CF05D701C5` (`corroborated`).
///
/// - FiveM Lua alias: `RequestModel`
/// - C++ signature: `void REQUEST_MODEL(Hash p0, BOOL p1)`
#[doc(alias = "REQUEST_MODEL")]
#[doc(alias = "RequestModel")]
#[inline]
pub fn request_model(p0: Hash, p1: bool) {
    invoke(0x9DB903CF05D701C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::REQUEST_NAMED_PTFX_ASSET` — Native ID `0x43F2B1700D4DCAC4` (`corroborated`).
///
/// - FiveM Lua alias: `RequestNamedPtfxAsset`
/// - C++ signature: `void REQUEST_NAMED_PTFX_ASSET(Hash p0)`
#[doc(alias = "REQUEST_NAMED_PTFX_ASSET")]
#[doc(alias = "RequestNamedPtfxAsset")]
#[inline]
pub fn request_named_ptfx_asset(p0: Hash) {
    invoke(0x43F2B1700D4DCAC4, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::SET_FOCUS_ENTITY` — Native ID `0x70B42CF66AA5122A` (`corroborated`).
///
/// - FiveM Lua alias: `SetFocusEntity`
/// - C++ signature: `void SET_FOCUS_ENTITY(Entity p0)`
#[doc(alias = "SET_FOCUS_ENTITY")]
#[doc(alias = "SetFocusEntity")]
#[inline]
pub fn set_focus_entity(p0: Entity) {
    invoke(0x70B42CF66AA5122A, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::SET_FOCUS_POS_AND_VEL` — Native ID `0x99BABF1DDA091077` (`corroborated`).
///
/// - FiveM Lua alias: `SetFocusPosAndVel`
/// - C++ signature: `void SET_FOCUS_POS_AND_VEL(Vector3 p0, Vector3 p1)`
#[doc(alias = "SET_FOCUS_POS_AND_VEL")]
#[doc(alias = "SetFocusPosAndVel")]
#[inline]
pub fn set_focus_pos_and_vel(p0: Vector3, p1: Vector3) {
    invoke(0x99BABF1DDA091077, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::SET_HD_AREA` — Native ID `0x05CA34B247746FA5` (`corroborated`).
///
/// - FiveM Lua alias: `SetHdArea`
/// - C++ signature: `void SET_HD_AREA(Vector3 p0, float p1)`
#[doc(alias = "SET_HD_AREA")]
#[doc(alias = "SetHdArea")]
#[inline]
pub fn set_hd_area(p0: Vector3, p1: f32) {
    invoke(0x05CA34B247746FA5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::SET_MODEL_AS_NO_LONGER_NEEDED` — Native ID `0xD742B065B5269106` (`corroborated`).
///
/// - FiveM Lua alias: `SetModelAsNoLongerNeeded`
/// - C++ signature: `void SET_MODEL_AS_NO_LONGER_NEEDED(Hash p0)`
#[doc(alias = "SET_MODEL_AS_NO_LONGER_NEEDED")]
#[doc(alias = "SetModelAsNoLongerNeeded")]
#[inline]
pub fn set_model_as_no_longer_needed(p0: Hash) {
    invoke(0xD742B065B5269106, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::SET_PLAYER_SWITCH_OUTRO` — Native ID `0xC13AA2AD9E8B21B2` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetPlayerSwitchOutro`
/// - C++ signature: `void SET_PLAYER_SWITCH_OUTRO(Vector3 p0, Vector3 p1, float p2, float p3, int p4)`
#[doc(alias = "SET_PLAYER_SWITCH_OUTRO")]
#[doc(alias = "SetPlayerSwitchOutro")]
#[inline]
pub fn set_player_switch_outro(p0: Vector3, p1: Vector3, p2: f32, p3: f32, p4: i32) {
    invoke(0xC13AA2AD9E8B21B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `STREAMING::_0x02D2C54BC7F55EA8` — Native ID `0x02D2C54BC7F55EA8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x02D2C54BC7F55EA8`
/// - C++ signature: `void _0x02D2C54BC7F55EA8()`
#[doc(alias = "_0x02D2C54BC7F55EA8")]
#[doc(alias = "N_0x02D2C54BC7F55EA8")]
#[inline]
pub fn _0x02d2c54bc7f55ea8() {
    invoke(0x02D2C54BC7F55EA8, |_| {})
}

/// `STREAMING::_0x05E8F916B13E5B9F` — Native ID `0x05E8F916B13E5B9F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x05E8F916B13E5B9F`
/// - C++ signature: `void _0x05E8F916B13E5B9F()`
#[doc(alias = "_0x05E8F916B13E5B9F")]
#[doc(alias = "N_0x05E8F916B13E5B9F")]
#[inline]
pub fn _0x05e8f916b13e5b9f() {
    invoke(0x05E8F916B13E5B9F, |_| {})
}

/// `STREAMING::_0x060375BA5678B755` — Native ID `0x060375BA5678B755` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x060375BA5678B755`
/// - C++ signature: `void _0x060375BA5678B755(int p0)`
#[doc(alias = "_0x060375BA5678B755")]
#[doc(alias = "N_0x060375BA5678B755")]
#[inline]
pub fn _0x060375ba5678b755(p0: i32) {
    invoke(0x060375BA5678B755, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::_0x0FA73EDF06E56BE5` — Native ID `0x0FA73EDF06E56BE5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0FA73EDF06E56BE5`
/// - C++ signature: `void _0x0FA73EDF06E56BE5(int p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x0FA73EDF06E56BE5")]
#[doc(alias = "N_0x0FA73EDF06E56BE5")]
#[inline]
pub fn _0x0fa73edf06e56be5(p0: i32, p1: bool, p2: bool) {
    invoke(0x0FA73EDF06E56BE5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `STREAMING::_0x1C5FD52FA5B1E5BE` — Native ID `0x1C5FD52FA5B1E5BE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1C5FD52FA5B1E5BE`
/// - C++ signature: `Hash _0x1C5FD52FA5B1E5BE(int p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x1C5FD52FA5B1E5BE")]
#[doc(alias = "N_0x1C5FD52FA5B1E5BE")]
#[inline]
pub fn _0x1c5fd52fa5b1e5be(p0: i32, p1: i32, p2: bool, p3: bool) -> Hash {
    invoke(0x1C5FD52FA5B1E5BE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `STREAMING::_0x24F432657ED52B5A` — Native ID `0x24F432657ED52B5A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x24F432657ED52B5A`
/// - C++ signature: `void _0x24F432657ED52B5A(Any p0, Any p1)`
#[doc(alias = "_0x24F432657ED52B5A")]
#[doc(alias = "N_0x24F432657ED52B5A")]
#[inline]
pub fn _0x24f432657ed52b5a(p0: Any, p1: Any) {
    invoke(0x24F432657ED52B5A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_0x2E10519A07E5E22B` — Native ID `0x2E10519A07E5E22B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2E10519A07E5E22B`
/// - C++ signature: `BOOL _0x2E10519A07E5E22B(Hash p0, int p1, Any p2)`
#[doc(alias = "_0x2E10519A07E5E22B")]
#[doc(alias = "N_0x2E10519A07E5E22B")]
#[inline]
pub fn _0x2e10519a07e5e22b(p0: Hash, p1: i32, p2: Any) -> bool {
    invoke(0x2E10519A07E5E22B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `STREAMING::_0x307E2A711E175731` — Native ID `0x307E2A711E175731` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x307E2A711E175731`
/// - C++ signature: `void _0x307E2A711E175731(int p0, int p1)`
#[doc(alias = "_0x307E2A711E175731")]
#[doc(alias = "N_0x307E2A711E175731")]
#[inline]
pub fn _0x307e2a711e175731(p0: i32, p1: i32) {
    invoke(0x307E2A711E175731, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_0x3666A6F0D1E16AE4` — Native ID `0x3666A6F0D1E16AE4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3666A6F0D1E16AE4`
/// - C++ signature: `BOOL _0x3666A6F0D1E16AE4(Entity p0, int p1, int p2)`
#[doc(alias = "_0x3666A6F0D1E16AE4")]
#[doc(alias = "N_0x3666A6F0D1E16AE4")]
#[inline]
pub fn _0x3666a6f0d1e16ae4(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0x3666A6F0D1E16AE4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `STREAMING::_0x36EB3900A8A0EB2F` — Native ID `0x36EB3900A8A0EB2F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x36EB3900A8A0EB2F`
/// - C++ signature: `BOOL _0x36EB3900A8A0EB2F(Any p0, Any p1, Entity p2, int p3, BOOL p4)`
#[doc(alias = "_0x36EB3900A8A0EB2F")]
#[doc(alias = "N_0x36EB3900A8A0EB2F")]
#[inline]
pub fn _0x36eb3900a8a0eb2f(p0: Any, p1: Any, p2: Entity, p3: i32, p4: bool) -> bool {
    invoke(0x36EB3900A8A0EB2F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `STREAMING::_0x40685E48ED5D7DE5` — Native ID `0x40685E48ED5D7DE5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x40685E48ED5D7DE5`
/// - C++ signature: `BOOL _0x40685E48ED5D7DE5(Entity p0)`
#[doc(alias = "_0x40685E48ED5D7DE5")]
#[doc(alias = "N_0x40685E48ED5D7DE5")]
#[inline]
pub fn _0x40685e48ed5d7de5(p0: Entity) -> bool {
    invoke(0x40685E48ED5D7DE5, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::_0x444D4E68C11F28C9` — Native ID `0x444D4E68C11F28C9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x444D4E68C11F28C9`
/// - C++ signature: `void _0x444D4E68C11F28C9()`
#[doc(alias = "_0x444D4E68C11F28C9")]
#[doc(alias = "N_0x444D4E68C11F28C9")]
#[inline]
pub fn _0x444d4e68c11f28c9() {
    invoke(0x444D4E68C11F28C9, |_| {})
}

/// `STREAMING::_0x4820097651A478B6` — Native ID `0x4820097651A478B6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4820097651A478B6`
/// - C++ signature: `void _0x4820097651A478B6()`
#[doc(alias = "_0x4820097651A478B6")]
#[doc(alias = "N_0x4820097651A478B6")]
#[inline]
pub fn _0x4820097651a478b6() {
    invoke(0x4820097651A478B6, |_| {})
}

/// `STREAMING::_0x56BA69A9C1652B41` — Native ID `0x56BA69A9C1652B41` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x56BA69A9C1652B41`
/// - C++ signature: `void _0x56BA69A9C1652B41()`
#[doc(alias = "_0x56BA69A9C1652B41")]
#[doc(alias = "N_0x56BA69A9C1652B41")]
#[inline]
pub fn _0x56ba69a9c1652b41() {
    invoke(0x56BA69A9C1652B41, |_| {})
}

/// `STREAMING::_0x67680E44A9AF860E` — Native ID `0x67680E44A9AF860E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67680E44A9AF860E`
/// - C++ signature: `void _0x67680E44A9AF860E(int p0, Entity p1)`
#[doc(alias = "_0x67680E44A9AF860E")]
#[doc(alias = "N_0x67680E44A9AF860E")]
#[inline]
pub fn _0x67680e44a9af860e(p0: i32, p1: Entity) {
    invoke(0x67680E44A9AF860E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_0x6935E212F470F8EE` — Native ID `0x6935E212F470F8EE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6935E212F470F8EE`
/// - C++ signature: `BOOL _0x6935E212F470F8EE(Entity p0, int p1)`
#[doc(alias = "_0x6935E212F470F8EE")]
#[doc(alias = "N_0x6935E212F470F8EE")]
#[inline]
pub fn _0x6935e212f470f8ee(p0: Entity, p1: i32) -> bool {
    invoke(0x6935E212F470F8EE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_0x7DE5578A4424564E` — Native ID `0x7DE5578A4424564E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7DE5578A4424564E`
/// - C++ signature: `BOOL _0x7DE5578A4424564E(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x7DE5578A4424564E")]
#[doc(alias = "N_0x7DE5578A4424564E")]
#[inline]
pub fn _0x7de5578a4424564e(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0x7DE5578A4424564E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `STREAMING::_0x81BF65AC657CD72E` — Native ID `0x81BF65AC657CD72E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x81BF65AC657CD72E`
/// - C++ signature: `BOOL _0x81BF65AC657CD72E()`
#[doc(alias = "_0x81BF65AC657CD72E")]
#[doc(alias = "N_0x81BF65AC657CD72E")]
#[inline]
pub fn _0x81bf65ac657cd72e() -> bool {
    invoke(0x81BF65AC657CD72E, |_| {})
}

/// `STREAMING::_0x8CD770D90B402AE8` — Native ID `0x8CD770D90B402AE8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8CD770D90B402AE8`
/// - C++ signature: `void _0x8CD770D90B402AE8(Any p0, BOOL p1)`
#[doc(alias = "_0x8CD770D90B402AE8")]
#[doc(alias = "N_0x8CD770D90B402AE8")]
#[inline]
pub fn _0x8cd770d90b402ae8(p0: Any, p1: bool) {
    invoke(0x8CD770D90B402AE8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_0x92EB55352A36EB37` — Native ID `0x92EB55352A36EB37` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x92EB55352A36EB37`
/// - C++ signature: `void _0x92EB55352A36EB37()`
#[doc(alias = "_0x92EB55352A36EB37")]
#[doc(alias = "N_0x92EB55352A36EB37")]
#[inline]
pub fn _0x92eb55352a36eb37() {
    invoke(0x92EB55352A36EB37, |_| {})
}

/// `STREAMING::_0x96C24F740576EE02` — Native ID `0x96C24F740576EE02` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x96C24F740576EE02`
/// - C++ signature: `BOOL _0x96C24F740576EE02(int p0, Entity p1, BOOL p2, Any p3)`
#[doc(alias = "_0x96C24F740576EE02")]
#[doc(alias = "N_0x96C24F740576EE02")]
#[inline]
pub fn _0x96c24f740576ee02(p0: i32, p1: Entity, p2: bool, p3: Any) -> bool {
    invoke(0x96C24F740576EE02, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `STREAMING::_0x96C6E47F52783B96` — Native ID `0x96C6E47F52783B96` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x96C6E47F52783B96`
/// - C++ signature: `void _0x96C6E47F52783B96(int p0, int p1)`
#[doc(alias = "_0x96C6E47F52783B96")]
#[doc(alias = "N_0x96C6E47F52783B96")]
#[inline]
pub fn _0x96c6e47f52783b96(p0: i32, p1: i32) {
    invoke(0x96C6E47F52783B96, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_0xAE5032B6D67DF055` — Native ID `0xAE5032B6D67DF055` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAE5032B6D67DF055`
/// - C++ signature: `BOOL _0xAE5032B6D67DF055(Entity p0, int p1, int p2)`
#[doc(alias = "_0xAE5032B6D67DF055")]
#[doc(alias = "N_0xAE5032B6D67DF055")]
#[inline]
pub fn _0xae5032b6d67df055(p0: Entity, p1: i32, p2: i32) -> bool {
    invoke(0xAE5032B6D67DF055, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `STREAMING::_0xBB37C9E0E033A2A5` — Native ID `0xBB37C9E0E033A2A5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBB37C9E0E033A2A5`
/// - C++ signature: `BOOL _0xBB37C9E0E033A2A5(Hash p0)`
#[doc(alias = "_0xBB37C9E0E033A2A5")]
#[doc(alias = "N_0xBB37C9E0E033A2A5")]
#[inline]
pub fn _0xbb37c9e0e033a2a5(p0: Hash) -> bool {
    invoke(0xBB37C9E0E033A2A5, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::_0xC1C7C0904B53C419` — Native ID `0xC1C7C0904B53C419` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC1C7C0904B53C419`
/// - C++ signature: `void _0xC1C7C0904B53C419(Entity p0, int p1, Entity p2, int p3)`
#[doc(alias = "_0xC1C7C0904B53C419")]
#[doc(alias = "N_0xC1C7C0904B53C419")]
#[inline]
pub fn _0xc1c7c0904b53c419(p0: Entity, p1: i32, p2: Entity, p3: i32) {
    invoke(0xC1C7C0904B53C419, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `STREAMING::_0xC2195EB4C8D8B319` — Native ID `0xC2195EB4C8D8B319` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC2195EB4C8D8B319`
/// - C++ signature: `void _0xC2195EB4C8D8B319(int p0, Any p1)`
#[doc(alias = "_0xC2195EB4C8D8B319")]
#[doc(alias = "N_0xC2195EB4C8D8B319")]
#[inline]
pub fn _0xc2195eb4c8d8b319(p0: i32, p1: Any) {
    invoke(0xC2195EB4C8D8B319, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_0xCDF4D1D82322E8B4` — Native ID `0xCDF4D1D82322E8B4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCDF4D1D82322E8B4`
/// - C++ signature: `void _0xCDF4D1D82322E8B4()`
#[doc(alias = "_0xCDF4D1D82322E8B4")]
#[doc(alias = "N_0xCDF4D1D82322E8B4")]
#[inline]
pub fn _0xcdf4d1d82322e8b4() {
    invoke(0xCDF4D1D82322E8B4, |_| {})
}

/// `STREAMING::_0xD0C1413D14AC9171` — Native ID `0xD0C1413D14AC9171` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD0C1413D14AC9171`
/// - C++ signature: `void _0xD0C1413D14AC9171()`
#[doc(alias = "_0xD0C1413D14AC9171")]
#[doc(alias = "N_0xD0C1413D14AC9171")]
#[inline]
pub fn _0xd0c1413d14ac9171() {
    invoke(0xD0C1413D14AC9171, |_| {})
}

/// `STREAMING::_0xD40E14D34DE9A5BE` — Native ID `0xD40E14D34DE9A5BE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD40E14D34DE9A5BE`
/// - C++ signature: `void _0xD40E14D34DE9A5BE()`
#[doc(alias = "_0xD40E14D34DE9A5BE")]
#[doc(alias = "N_0xD40E14D34DE9A5BE")]
#[inline]
pub fn _0xd40e14d34de9a5be() {
    invoke(0xD40E14D34DE9A5BE, |_| {})
}

/// `STREAMING::_0xD987FDDB1BFED843` — Native ID `0xD987FDDB1BFED843` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD987FDDB1BFED843`
/// - C++ signature: `BOOL _0xD987FDDB1BFED843(Entity p0, Any p1)`
#[doc(alias = "_0xD987FDDB1BFED843")]
#[doc(alias = "N_0xD987FDDB1BFED843")]
#[inline]
pub fn _0xd987fddb1bfed843(p0: Entity, p1: Any) -> bool {
    invoke(0xD987FDDB1BFED843, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_0xD9EAEE483BF333D0` — Native ID `0xD9EAEE483BF333D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD9EAEE483BF333D0`
/// - C++ signature: `void _0xD9EAEE483BF333D0(Hash p0)`
#[doc(alias = "_0xD9EAEE483BF333D0")]
#[doc(alias = "N_0xD9EAEE483BF333D0")]
#[inline]
pub fn _0xd9eaee483bf333d0(p0: Hash) {
    invoke(0xD9EAEE483BF333D0, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::_0xE1B0BCC79A07F917` — Native ID `0xE1B0BCC79A07F917` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE1B0BCC79A07F917`
/// - C++ signature: `Hash _0xE1B0BCC79A07F917(int p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xE1B0BCC79A07F917")]
#[doc(alias = "N_0xE1B0BCC79A07F917")]
#[inline]
pub fn _0xe1b0bcc79a07f917(p0: i32, p1: i32, p2: bool, p3: bool) -> Hash {
    invoke(0xE1B0BCC79A07F917, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `STREAMING::_0xFD5D0406E0A81C8A` — Native ID `0xFD5D0406E0A81C8A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFD5D0406E0A81C8A`
/// - C++ signature: `void _0xFD5D0406E0A81C8A(int p0, BOOL p1)`
#[doc(alias = "_0xFD5D0406E0A81C8A")]
#[doc(alias = "N_0xFD5D0406E0A81C8A")]
#[inline]
pub fn _0xfd5d0406e0a81c8a(p0: i32, p1: bool) {
    invoke(0xFD5D0406E0A81C8A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_HAS_SCENARIO_TYPE_LOADED` — Native ID `0xD1BF6B5B6BD836B2` (`guide`).
///
/// - FiveM Lua alias: `_HasScenarioTypeLoaded`
/// - C++ signature: `BOOL _HAS_SCENARIO_TYPE_LOADED(Hash p0, BOOL p1)`
#[doc(alias = "_HAS_SCENARIO_TYPE_LOADED")]
#[doc(alias = "_HasScenarioTypeLoaded")]
#[inline]
pub fn _has_scenario_type_loaded(p0: Hash, p1: bool) -> bool {
    invoke(0xD1BF6B5B6BD836B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STREAMING::_IS_MODEL_AN_OBJECT` — Native ID `0xF3059961D8B11E46` (`guide`).
///
/// - FiveM Lua alias: `_IsModelAnObject`
/// - C++ signature: `BOOL _IS_MODEL_AN_OBJECT(Hash p0)`
#[doc(alias = "_IS_MODEL_AN_OBJECT")]
#[doc(alias = "_IsModelAnObject")]
#[inline]
pub fn _is_model_an_object(p0: Hash) -> bool {
    invoke(0xF3059961D8B11E46, |args| {
        push_arg(args, &p0);
    })
}

/// `STREAMING::_REMOVE_SCENARIO_ASSET` — Native ID `0x35A5067AB1222616` (`guide`).
///
/// - FiveM Lua alias: `_RemoveScenarioAsset`
/// - C++ signature: `BOOL _REMOVE_SCENARIO_ASSET(Hash p0)`
#[doc(alias = "_REMOVE_SCENARIO_ASSET")]
#[doc(alias = "_RemoveScenarioAsset")]
#[inline]
pub fn _remove_scenario_asset(p0: Hash) -> bool {
    invoke(0x35A5067AB1222616, |args| {
        push_arg(args, &p0);
    })
}
