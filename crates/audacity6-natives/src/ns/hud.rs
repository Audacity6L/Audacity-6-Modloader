//! GTA VI `HUD` native functions (66 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `HUD::BUSYSPINNER_IS_ON` — Native ID `0x209EC5DE7DC4084E` (`corroborated`).
///
/// - FiveM Lua alias: `BusyspinnerIsOn`
/// - C++ signature: `BOOL BUSYSPINNER_IS_ON()`
#[doc(alias = "BUSYSPINNER_IS_ON")]
#[doc(alias = "BusyspinnerIsOn")]
#[inline]
pub fn busyspinner_is_on() -> bool {
    invoke(0x209EC5DE7DC4084E, |_| {})
}

/// `HUD::BUSYSPINNER_OFF` — Native ID `0xF157B2F9A70BBE46` (`corroborated`).
///
/// - FiveM Lua alias: `BusyspinnerOff`
/// - C++ signature: `void BUSYSPINNER_OFF()`
#[doc(alias = "BUSYSPINNER_OFF")]
#[doc(alias = "BusyspinnerOff")]
#[inline]
pub fn busyspinner_off() {
    invoke(0xF157B2F9A70BBE46, |_| {})
}

/// `HUD::DOES_BLIP_EXIST` — Native ID `0xBF7F4C4E327D05E8` (`corroborated`).
///
/// - FiveM Lua alias: `DoesBlipExist`
/// - C++ signature: `BOOL DOES_BLIP_EXIST(int p0)`
#[doc(alias = "DOES_BLIP_EXIST")]
#[doc(alias = "DoesBlipExist")]
#[inline]
pub fn does_blip_exist(p0: i32) -> bool {
    invoke(0xBF7F4C4E327D05E8, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::GET_BLIP_COORDS` — Native ID `0x684259FCDFE3CE68` (`corroborated`).
///
/// - FiveM Lua alias: `GetBlipCoords`
/// - C++ signature: `Vector3 GET_BLIP_COORDS(int p0)`
#[doc(alias = "GET_BLIP_COORDS")]
#[doc(alias = "GetBlipCoords")]
#[inline]
pub fn get_blip_coords(p0: i32) -> Vector3 {
    invoke(0x684259FCDFE3CE68, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::GET_BLIP_FROM_ENTITY` — Native ID `0x4292902F92D3BE57` (`corroborated`).
///
/// - FiveM Lua alias: `GetBlipFromEntity`
/// - C++ signature: `int GET_BLIP_FROM_ENTITY(Entity p0, Hash p1)`
#[doc(alias = "GET_BLIP_FROM_ENTITY")]
#[doc(alias = "GetBlipFromEntity")]
#[inline]
pub fn get_blip_from_entity(p0: Entity, p1: Hash) -> i32 {
    invoke(0x4292902F92D3BE57, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::GET_HUD_SCREEN_POSITION_FROM_WORLD_POSITION` — Native ID `0x710EF4BD4C637E9D` (`corroborated`).
///
/// - FiveM Lua alias: `GetHudScreenPositionFromWorldPosition`
/// - C++ signature: `int GET_HUD_SCREEN_POSITION_FROM_WORLD_POSITION(Vector3 p0, Any p1, Any p2)`
#[doc(alias = "GET_HUD_SCREEN_POSITION_FROM_WORLD_POSITION")]
#[doc(alias = "GetHudScreenPositionFromWorldPosition")]
#[inline]
pub fn get_hud_screen_position_from_world_position(p0: Vector3, p1: Any, p2: Any) -> i32 {
    invoke(0x710EF4BD4C637E9D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `HUD::IS_WAYPOINT_ACTIVE` — Native ID `0x3954A11BDFD4E440` (`corroborated`).
///
/// - FiveM Lua alias: `IsWaypointActive`
/// - C++ signature: `BOOL IS_WAYPOINT_ACTIVE()`
#[doc(alias = "IS_WAYPOINT_ACTIVE")]
#[doc(alias = "IsWaypointActive")]
#[inline]
pub fn is_waypoint_active() -> bool {
    invoke(0x3954A11BDFD4E440, |_| {})
}

/// `HUD::OPEN_REPORTUGC_MENU` — Native ID `0x450048896ACC781D` (`inferred-medium`).
///
/// - FiveM Lua alias: `OpenReportugcMenu`
/// - C++ signature: `void OPEN_REPORTUGC_MENU()`
#[doc(alias = "OPEN_REPORTUGC_MENU")]
#[doc(alias = "OpenReportugcMenu")]
#[inline]
pub fn open_reportugc_menu() {
    invoke(0x450048896ACC781D, |_| {})
}

/// `HUD::REMOVE_BLIP` — Native ID `0xB8555AB50D3C3625` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveBlip`
/// - C++ signature: `void REMOVE_BLIP(Any p0)`
#[doc(alias = "REMOVE_BLIP")]
#[doc(alias = "RemoveBlip")]
#[inline]
pub fn remove_blip(p0: Any) {
    invoke(0xB8555AB50D3C3625, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::SET_BLIP_COORDS` — Native ID `0x1DC2B631B0098B0A` (`corroborated`).
///
/// - FiveM Lua alias: `SetBlipCoords`
/// - C++ signature: `BOOL SET_BLIP_COORDS(int p0, Vector3 p1)`
#[doc(alias = "SET_BLIP_COORDS")]
#[doc(alias = "SetBlipCoords")]
#[inline]
pub fn set_blip_coords(p0: i32, p1: Vector3) -> bool {
    invoke(0x1DC2B631B0098B0A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::SET_BLIP_NAME_TO_PLAYER_NAME` — Native ID `0xE43D4BA6F6C22A5C` (`corroborated`).
///
/// - FiveM Lua alias: `SetBlipNameToPlayerName`
/// - C++ signature: `void SET_BLIP_NAME_TO_PLAYER_NAME(int p0, int p1)`
#[doc(alias = "SET_BLIP_NAME_TO_PLAYER_NAME")]
#[doc(alias = "SetBlipNameToPlayerName")]
#[inline]
pub fn set_blip_name_to_player_name(p0: i32, p1: i32) {
    invoke(0xE43D4BA6F6C22A5C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::SET_BLIP_SCALE` — Native ID `0x84D05DA82C78BBE9` (`corroborated`).
///
/// - FiveM Lua alias: `SetBlipScale`
/// - C++ signature: `BOOL SET_BLIP_SCALE(int p0, float p1)`
#[doc(alias = "SET_BLIP_SCALE")]
#[doc(alias = "SetBlipScale")]
#[inline]
pub fn set_blip_scale(p0: i32, p1: f32) -> bool {
    invoke(0x84D05DA82C78BBE9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::SET_BLIP_SPRITE` — Native ID `0xF812ADA38B08B2CD` (`corroborated`).
///
/// - FiveM Lua alias: `SetBlipSprite`
/// - C++ signature: `void SET_BLIP_SPRITE(int p0, Hash p1, BOOL p2)`
#[doc(alias = "SET_BLIP_SPRITE")]
#[doc(alias = "SetBlipSprite")]
#[inline]
pub fn set_blip_sprite(p0: i32, p1: Hash, p2: bool) {
    invoke(0xF812ADA38B08B2CD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `HUD::SET_MINIMAP_FOW_REVEAL_COORDINATE` — Native ID `0xA99134918CCB7BFD` (`corroborated`).
///
/// - FiveM Lua alias: `SetMinimapFowRevealCoordinate`
/// - C++ signature: `void SET_MINIMAP_FOW_REVEAL_COORDINATE(Vector3 p0, Hash p1)`
#[doc(alias = "SET_MINIMAP_FOW_REVEAL_COORDINATE")]
#[doc(alias = "SetMinimapFowRevealCoordinate")]
#[inline]
pub fn set_minimap_fow_reveal_coordinate(p0: Vector3, p1: Hash) {
    invoke(0xA99134918CCB7BFD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::SET_TEXT_RENDER_ID` — Native ID `0xD72A98A81AAF321E` (`corroborated`).
///
/// - FiveM Lua alias: `SetTextRenderId`
/// - C++ signature: `void SET_TEXT_RENDER_ID(int p0)`
#[doc(alias = "SET_TEXT_RENDER_ID")]
#[doc(alias = "SetTextRenderId")]
#[inline]
pub fn set_text_render_id(p0: i32) {
    invoke(0xD72A98A81AAF321E, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::SET_WAYPOINT_OFF` — Native ID `0xFDF2CBC60573BE17` (`corroborated`).
///
/// - FiveM Lua alias: `SetWaypointOff`
/// - C++ signature: `void SET_WAYPOINT_OFF()`
#[doc(alias = "SET_WAYPOINT_OFF")]
#[doc(alias = "SetWaypointOff")]
#[inline]
pub fn set_waypoint_off() {
    invoke(0xFDF2CBC60573BE17, |_| {})
}

/// `HUD::TRIGGER_SONAR_BLIP` — Native ID `0xC3203F118D22BCD0` (`corroborated`).
///
/// - FiveM Lua alias: `TriggerSonarBlip`
/// - C++ signature: `void TRIGGER_SONAR_BLIP(Hash p0, float p1, float p2, float p3)`
#[doc(alias = "TRIGGER_SONAR_BLIP")]
#[doc(alias = "TriggerSonarBlip")]
#[inline]
pub fn trigger_sonar_blip(p0: Hash, p1: f32, p2: f32, p3: f32) {
    invoke(0xC3203F118D22BCD0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `HUD::UNLOCK_MINIMAP_ANGLE` — Native ID `0xE8643D5FAC8C2171` (`corroborated`).
///
/// - FiveM Lua alias: `UnlockMinimapAngle`
/// - C++ signature: `void UNLOCK_MINIMAP_ANGLE()`
#[doc(alias = "UNLOCK_MINIMAP_ANGLE")]
#[doc(alias = "UnlockMinimapAngle")]
#[inline]
pub fn unlock_minimap_angle() {
    invoke(0xE8643D5FAC8C2171, |_| {})
}

/// `HUD::_0x1B95E258670B3C14` — Native ID `0x1B95E258670B3C14` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1B95E258670B3C14`
/// - C++ signature: `void _0x1B95E258670B3C14(BOOL p0)`
#[doc(alias = "_0x1B95E258670B3C14")]
#[doc(alias = "N_0x1B95E258670B3C14")]
#[inline]
pub fn _0x1b95e258670b3c14(p0: bool) {
    invoke(0x1B95E258670B3C14, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_0x2DC925CBECF754D5` — Native ID `0x2DC925CBECF754D5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2DC925CBECF754D5`
/// - C++ signature: `void _0x2DC925CBECF754D5(int p0, Entity p1)`
#[doc(alias = "_0x2DC925CBECF754D5")]
#[doc(alias = "N_0x2DC925CBECF754D5")]
#[inline]
pub fn _0x2dc925cbecf754d5(p0: i32, p1: Entity) {
    invoke(0x2DC925CBECF754D5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_0x3CC4FD795B03AF0A` — Native ID `0x3CC4FD795B03AF0A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3CC4FD795B03AF0A`
/// - C++ signature: `int _0x3CC4FD795B03AF0A(Entity p0)`
#[doc(alias = "_0x3CC4FD795B03AF0A")]
#[doc(alias = "N_0x3CC4FD795B03AF0A")]
#[inline]
pub fn _0x3cc4fd795b03af0a(p0: Entity) -> i32 {
    invoke(0x3CC4FD795B03AF0A, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_0x5A802FD298FC7A2C` — Native ID `0x5A802FD298FC7A2C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5A802FD298FC7A2C`
/// - C++ signature: `void _0x5A802FD298FC7A2C(int p0, int p1, int p2, int p3)`
#[doc(alias = "_0x5A802FD298FC7A2C")]
#[doc(alias = "N_0x5A802FD298FC7A2C")]
#[inline]
pub fn _0x5a802fd298fc7a2c(p0: i32, p1: i32, p2: i32, p3: i32) {
    invoke(0x5A802FD298FC7A2C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `HUD::_0xB4FE99E6417FB9C0` — Native ID `0xB4FE99E6417FB9C0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB4FE99E6417FB9C0`
/// - C++ signature: `BOOL _0xB4FE99E6417FB9C0(int p0, BOOL p1)`
#[doc(alias = "_0xB4FE99E6417FB9C0")]
#[doc(alias = "N_0xB4FE99E6417FB9C0")]
#[inline]
pub fn _0xb4fe99e6417fb9c0(p0: i32, p1: bool) -> bool {
    invoke(0xB4FE99E6417FB9C0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_0xC0DFB7B3685F237B` — Native ID `0xC0DFB7B3685F237B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC0DFB7B3685F237B`
/// - C++ signature: `BOOL _0xC0DFB7B3685F237B(Entity p0, Any p1)`
#[doc(alias = "_0xC0DFB7B3685F237B")]
#[doc(alias = "N_0xC0DFB7B3685F237B")]
#[inline]
pub fn _0xc0dfb7b3685f237b(p0: Entity, p1: Any) -> bool {
    invoke(0xC0DFB7B3685F237B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_0xC153EA3E71DE8BD8` — Native ID `0xC153EA3E71DE8BD8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC153EA3E71DE8BD8`
/// - C++ signature: `void _0xC153EA3E71DE8BD8(BOOL p0)`
#[doc(alias = "_0xC153EA3E71DE8BD8")]
#[doc(alias = "N_0xC153EA3E71DE8BD8")]
#[inline]
pub fn _0xc153ea3e71de8bd8(p0: bool) {
    invoke(0xC153EA3E71DE8BD8, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_0xC6FC12853E50A12C` — Native ID `0xC6FC12853E50A12C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC6FC12853E50A12C`
/// - C++ signature: `int _0xC6FC12853E50A12C(Entity p0)`
#[doc(alias = "_0xC6FC12853E50A12C")]
#[doc(alias = "N_0xC6FC12853E50A12C")]
#[inline]
pub fn _0xc6fc12853e50a12c(p0: Entity) -> i32 {
    invoke(0xC6FC12853E50A12C, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_0xD914996C71387FF6` — Native ID `0xD914996C71387FF6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD914996C71387FF6`
/// - C++ signature: `void _0xD914996C71387FF6(int p0, Hash p1)`
#[doc(alias = "_0xD914996C71387FF6")]
#[doc(alias = "N_0xD914996C71387FF6")]
#[inline]
pub fn _0xd914996c71387ff6(p0: i32, p1: Hash) {
    invoke(0xD914996C71387FF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_0xEA9D86AA43C6E811` — Native ID `0xEA9D86AA43C6E811` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA9D86AA43C6E811`
/// - C++ signature: `void _0xEA9D86AA43C6E811(Entity p0, int p1)`
#[doc(alias = "_0xEA9D86AA43C6E811")]
#[doc(alias = "N_0xEA9D86AA43C6E811")]
#[inline]
pub fn _0xea9d86aa43c6e811(p0: Entity, p1: i32) {
    invoke(0xEA9D86AA43C6E811, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_0xF55FE44ED5868091` — Native ID `0xF55FE44ED5868091` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF55FE44ED5868091`
/// - C++ signature: `void _0xF55FE44ED5868091(float p0)`
#[doc(alias = "_0xF55FE44ED5868091")]
#[doc(alias = "N_0xF55FE44ED5868091")]
#[inline]
pub fn _0xf55fe44ed5868091(p0: f32) {
    invoke(0xF55FE44ED5868091, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_BUSYSPINNER_SET_TEXT` — Native ID `0x33BAC61B8087328A` (`guide`).
///
/// - FiveM Lua alias: `_BusyspinnerSetText`
/// - C++ signature: `void _BUSYSPINNER_SET_TEXT(Any p0)`
#[doc(alias = "_BUSYSPINNER_SET_TEXT")]
#[doc(alias = "_BusyspinnerSetText")]
#[inline]
pub fn _busyspinner_set_text(p0: Any) {
    invoke(0x33BAC61B8087328A, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_GET_COLOR_FROM_NAME` — Native ID `0x05064E36467E22D2` (`guide`).
///
/// - FiveM Lua alias: `_GetColorFromName`
/// - C++ signature: `void _GET_COLOR_FROM_NAME(Hash p0, Any p1, Any p2, Any p3, Any p4)`
#[doc(alias = "_GET_COLOR_FROM_NAME")]
#[doc(alias = "_GetColorFromName")]
#[inline]
pub fn _get_color_from_name(p0: Hash, p1: Any, p2: Any, p3: Any, p4: Any) {
    invoke(0x05064E36467E22D2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `HUD::_UI_PROMPT_CLEAR_HORIZONTAL_ORIENTATION` — Native ID `0xBEBD6CD59F6ACA73` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptClearHorizontalOrientation`
/// - C++ signature: `void _UI_PROMPT_CLEAR_HORIZONTAL_ORIENTATION(int p0)`
#[doc(alias = "_UI_PROMPT_CLEAR_HORIZONTAL_ORIENTATION")]
#[doc(alias = "_UiPromptClearHorizontalOrientation")]
#[inline]
pub fn _ui_prompt_clear_horizontal_orientation(p0: i32) {
    invoke(0xBEBD6CD59F6ACA73, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_CONTEXT_SET_POINT` — Native ID `0xD3C7B04C517B3A11` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptContextSetPoint`
/// - C++ signature: `void _UI_PROMPT_CONTEXT_SET_POINT(int p0, Vector3 p1)`
#[doc(alias = "_UI_PROMPT_CONTEXT_SET_POINT")]
#[doc(alias = "_UiPromptContextSetPoint")]
#[inline]
pub fn _ui_prompt_context_set_point(p0: i32, p1: Vector3) {
    invoke(0xD3C7B04C517B3A11, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_CONTEXT_SET_RADIUS` — Native ID `0x48835B97F38E7FFE` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptContextSetRadius`
/// - C++ signature: `void _UI_PROMPT_CONTEXT_SET_RADIUS(int p0, float p1)`
#[doc(alias = "_UI_PROMPT_CONTEXT_SET_RADIUS")]
#[doc(alias = "_UiPromptContextSetRadius")]
#[inline]
pub fn _ui_prompt_context_set_radius(p0: i32, p1: f32) {
    invoke(0x48835B97F38E7FFE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_CONTEXT_SET_VOLUME` — Native ID `0x998BDC41B2EF8BF9` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptContextSetVolume`
/// - C++ signature: `void _UI_PROMPT_CONTEXT_SET_VOLUME(int p0, Entity p1)`
#[doc(alias = "_UI_PROMPT_CONTEXT_SET_VOLUME")]
#[doc(alias = "_UiPromptContextSetVolume")]
#[inline]
pub fn _ui_prompt_context_set_volume(p0: i32, p1: Entity) {
    invoke(0x998BDC41B2EF8BF9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_DELETE` — Native ID `0xB2EC30A6FF121772` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptDelete`
/// - C++ signature: `void _UI_PROMPT_DELETE(int p0)`
#[doc(alias = "_UI_PROMPT_DELETE")]
#[doc(alias = "_UiPromptDelete")]
#[inline]
pub fn _ui_prompt_delete(p0: i32) {
    invoke(0xB2EC30A6FF121772, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_HAS_HOLD_MODE_COMPLETED` — Native ID `0xBF10F9E81F09A0F9` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptHasHoldModeCompleted`
/// - C++ signature: `BOOL _UI_PROMPT_HAS_HOLD_MODE_COMPLETED(int p0)`
#[doc(alias = "_UI_PROMPT_HAS_HOLD_MODE_COMPLETED")]
#[doc(alias = "_UiPromptHasHoldModeCompleted")]
#[inline]
pub fn _ui_prompt_has_hold_mode_completed(p0: i32) -> bool {
    invoke(0xBF10F9E81F09A0F9, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_IS_ENABLED` — Native ID `0x4A7480D7F2FF1220` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptIsEnabled`
/// - C++ signature: `BOOL _UI_PROMPT_IS_ENABLED(int p0)`
#[doc(alias = "_UI_PROMPT_IS_ENABLED")]
#[doc(alias = "_UiPromptIsEnabled")]
#[inline]
pub fn _ui_prompt_is_enabled(p0: i32) -> bool {
    invoke(0x4A7480D7F2FF1220, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_IS_JUST_PRESSED` — Native ID `0xE2C0533AD878339E` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptIsJustPressed`
/// - C++ signature: `BOOL _UI_PROMPT_IS_JUST_PRESSED(int p0)`
#[doc(alias = "_UI_PROMPT_IS_JUST_PRESSED")]
#[doc(alias = "_UiPromptIsJustPressed")]
#[inline]
pub fn _ui_prompt_is_just_pressed(p0: i32) -> bool {
    invoke(0xE2C0533AD878339E, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_IS_PRESSED` — Native ID `0xFF799680DE19F1DC` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptIsPressed`
/// - C++ signature: `BOOL _UI_PROMPT_IS_PRESSED(int p0)`
#[doc(alias = "_UI_PROMPT_IS_PRESSED")]
#[doc(alias = "_UiPromptIsPressed")]
#[inline]
pub fn _ui_prompt_is_pressed(p0: i32) -> bool {
    invoke(0xFF799680DE19F1DC, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_IS_VALID` — Native ID `0x22EA7656CB8B9604` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptIsValid`
/// - C++ signature: `BOOL _UI_PROMPT_IS_VALID(int p0)`
#[doc(alias = "_UI_PROMPT_IS_VALID")]
#[doc(alias = "_UiPromptIsValid")]
#[inline]
pub fn _ui_prompt_is_valid(p0: i32) -> bool {
    invoke(0x22EA7656CB8B9604, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_REGISTER_BEGIN` — Native ID `0xA5AE6BE6FB06821B` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptRegisterBegin`
/// - C++ signature: `int _UI_PROMPT_REGISTER_BEGIN()`
#[doc(alias = "_UI_PROMPT_REGISTER_BEGIN")]
#[doc(alias = "_UiPromptRegisterBegin")]
#[inline]
pub fn _ui_prompt_register_begin() -> i32 {
    invoke(0xA5AE6BE6FB06821B, |_| {})
}

/// `HUD::_UI_PROMPT_REGISTER_END` — Native ID `0x5DD527460855D969` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptRegisterEnd`
/// - C++ signature: `void _UI_PROMPT_REGISTER_END(int p0)`
#[doc(alias = "_UI_PROMPT_REGISTER_END")]
#[doc(alias = "_UiPromptRegisterEnd")]
#[inline]
pub fn _ui_prompt_register_end(p0: i32) {
    invoke(0x5DD527460855D969, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_SET_ALLOWED_ACTION` — Native ID `0x7C34F150A9A3E31E` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetAllowedAction`
/// - C++ signature: `void _UI_PROMPT_SET_ALLOWED_ACTION(int p0, Hash p1)`
#[doc(alias = "_UI_PROMPT_SET_ALLOWED_ACTION")]
#[doc(alias = "_UiPromptSetAllowedAction")]
#[inline]
pub fn _ui_prompt_set_allowed_action(p0: i32, p1: Hash) {
    invoke(0x7C34F150A9A3E31E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_ATTRIBUTE` — Native ID `0x1D1E7FC0A9F1892A` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetAttribute`
/// - C++ signature: `void _UI_PROMPT_SET_ATTRIBUTE(int p0, int p1, BOOL p2)`
#[doc(alias = "_UI_PROMPT_SET_ATTRIBUTE")]
#[doc(alias = "_UiPromptSetAttribute")]
#[inline]
pub fn _ui_prompt_set_attribute(p0: i32, p1: i32, p2: bool) {
    invoke(0x1D1E7FC0A9F1892A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `HUD::_UI_PROMPT_SET_CONTROL_ACTION` — Native ID `0x6B5F7DA74ACAD48B` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetControlAction`
/// - C++ signature: `int _UI_PROMPT_SET_CONTROL_ACTION(int p0, Hash p1)`
#[doc(alias = "_UI_PROMPT_SET_CONTROL_ACTION")]
#[doc(alias = "_UiPromptSetControlAction")]
#[inline]
pub fn _ui_prompt_set_control_action(p0: i32, p1: Hash) -> i32 {
    invoke(0x6B5F7DA74ACAD48B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_ENABLED` — Native ID `0xC59CF2DE75F04B2F` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetEnabled`
/// - C++ signature: `void _UI_PROMPT_SET_ENABLED(int p0, BOOL p1)`
#[doc(alias = "_UI_PROMPT_SET_ENABLED")]
#[doc(alias = "_UiPromptSetEnabled")]
#[inline]
pub fn _ui_prompt_set_enabled(p0: i32, p1: bool) {
    invoke(0xC59CF2DE75F04B2F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_HOLD_AUTO_FILL_MODE` — Native ID `0xC83EBA29C316CD18` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetHoldAutoFillMode`
/// - C++ signature: `void _UI_PROMPT_SET_HOLD_AUTO_FILL_MODE(int p0, int p1, int p2)`
#[doc(alias = "_UI_PROMPT_SET_HOLD_AUTO_FILL_MODE")]
#[doc(alias = "_UiPromptSetHoldAutoFillMode")]
#[inline]
pub fn _ui_prompt_set_hold_auto_fill_mode(p0: i32, p1: i32, p2: i32) {
    invoke(0xC83EBA29C316CD18, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `HUD::_UI_PROMPT_SET_HOLD_INDEFINITELY_MODE` — Native ID `0x14D07D2E15A330B1` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetHoldIndefinitelyMode`
/// - C++ signature: `void _UI_PROMPT_SET_HOLD_INDEFINITELY_MODE(int p0)`
#[doc(alias = "_UI_PROMPT_SET_HOLD_INDEFINITELY_MODE")]
#[doc(alias = "_UiPromptSetHoldIndefinitelyMode")]
#[inline]
pub fn _ui_prompt_set_hold_indefinitely_mode(p0: i32) {
    invoke(0x14D07D2E15A330B1, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_SET_MASH_AUTO_FILL_MODE` — Native ID `0x833997FE93C6A782` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetMashAutoFillMode`
/// - C++ signature: `void _UI_PROMPT_SET_MASH_AUTO_FILL_MODE(int p0, int p1, int p2)`
#[doc(alias = "_UI_PROMPT_SET_MASH_AUTO_FILL_MODE")]
#[doc(alias = "_UiPromptSetMashAutoFillMode")]
#[inline]
pub fn _ui_prompt_set_mash_auto_fill_mode(p0: i32, p1: i32, p2: i32) {
    invoke(0x833997FE93C6A782, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `HUD::_UI_PROMPT_SET_MASH_INDEFINITELY_MODE` — Native ID `0xED8D8D8B8499176C` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetMashIndefinitelyMode`
/// - C++ signature: `void _UI_PROMPT_SET_MASH_INDEFINITELY_MODE(int p0)`
#[doc(alias = "_UI_PROMPT_SET_MASH_INDEFINITELY_MODE")]
#[doc(alias = "_UiPromptSetMashIndefinitelyMode")]
#[inline]
pub fn _ui_prompt_set_mash_indefinitely_mode(p0: i32) {
    invoke(0xED8D8D8B8499176C, |args| {
        push_arg(args, &p0);
    })
}

/// `HUD::_UI_PROMPT_SET_MASH_MANUAL_MODE` — Native ID `0x742C3E39CD208D62` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetMashManualMode`
/// - C++ signature: `void _UI_PROMPT_SET_MASH_MANUAL_MODE(int p0, float p1, float p2, float p3, float p4)`
#[doc(alias = "_UI_PROMPT_SET_MASH_MANUAL_MODE")]
#[doc(alias = "_UiPromptSetMashManualMode")]
#[inline]
pub fn _ui_prompt_set_mash_manual_mode(p0: i32, p1: f32, p2: f32, p3: f32, p4: f32) {
    invoke(0x742C3E39CD208D62, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `HUD::_UI_PROMPT_SET_MASH_MANUAL_MODE_DECAY_SPEED` — Native ID `0x80464BCE82C6C3DB` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetMashManualModeDecaySpeed`
/// - C++ signature: `void _UI_PROMPT_SET_MASH_MANUAL_MODE_DECAY_SPEED(int p0, float p1)`
#[doc(alias = "_UI_PROMPT_SET_MASH_MANUAL_MODE_DECAY_SPEED")]
#[doc(alias = "_UiPromptSetMashManualModeDecaySpeed")]
#[inline]
pub fn _ui_prompt_set_mash_manual_mode_decay_speed(p0: i32, p1: f32) {
    invoke(0x80464BCE82C6C3DB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_MASH_MANUAL_MODE_INCREASE_PER_PRESS` — Native ID `0x9FC957AA5F2E2863` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetMashManualModeIncreasePerPress`
/// - C++ signature: `void _UI_PROMPT_SET_MASH_MANUAL_MODE_INCREASE_PER_PRESS(int p0, float p1)`
#[doc(alias = "_UI_PROMPT_SET_MASH_MANUAL_MODE_INCREASE_PER_PRESS")]
#[doc(alias = "_UiPromptSetMashManualModeIncreasePerPress")]
#[inline]
pub fn _ui_prompt_set_mash_manual_mode_increase_per_press(p0: i32, p1: f32) {
    invoke(0x9FC957AA5F2E2863, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_MASH_MANUAL_MODE_PRESSED_GROWTH_SPEED` — Native ID `0x67A7D3D6A9244D90` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetMashManualModePressedGrowthSpeed`
/// - C++ signature: `void _UI_PROMPT_SET_MASH_MANUAL_MODE_PRESSED_GROWTH_SPEED(int p0, float p1)`
#[doc(alias = "_UI_PROMPT_SET_MASH_MANUAL_MODE_PRESSED_GROWTH_SPEED")]
#[doc(alias = "_UiPromptSetMashManualModePressedGrowthSpeed")]
#[inline]
pub fn _ui_prompt_set_mash_manual_mode_pressed_growth_speed(p0: i32, p1: f32) {
    invoke(0x67A7D3D6A9244D90, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_MASH_MODE` — Native ID `0xF8E3808E209BDC40` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetMashMode`
/// - C++ signature: `void _UI_PROMPT_SET_MASH_MODE(int p0, int p1)`
#[doc(alias = "_UI_PROMPT_SET_MASH_MODE")]
#[doc(alias = "_UiPromptSetMashMode")]
#[inline]
pub fn _ui_prompt_set_mash_mode(p0: i32, p1: i32) {
    invoke(0xF8E3808E209BDC40, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_MASH_WITH_RESISTANCE_MODE` — Native ID `0xA105860A32E4200E` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetMashWithResistanceMode`
/// - C++ signature: `void _UI_PROMPT_SET_MASH_WITH_RESISTANCE_MODE(int p0, int p1, float p2, float p3)`
#[doc(alias = "_UI_PROMPT_SET_MASH_WITH_RESISTANCE_MODE")]
#[doc(alias = "_UiPromptSetMashWithResistanceMode")]
#[inline]
pub fn _ui_prompt_set_mash_with_resistance_mode(p0: i32, p1: i32, p2: f32, p3: f32) {
    invoke(0xA105860A32E4200E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `HUD::_UI_PROMPT_SET_PRESSED_TIMED_MODE` — Native ID `0xAE2ABD89EB8C2C50` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetPressedTimedMode`
/// - C++ signature: `void _UI_PROMPT_SET_PRESSED_TIMED_MODE(int p0, int p1)`
#[doc(alias = "_UI_PROMPT_SET_PRESSED_TIMED_MODE")]
#[doc(alias = "_UiPromptSetPressedTimedMode")]
#[inline]
pub fn _ui_prompt_set_pressed_timed_mode(p0: i32, p1: i32) {
    invoke(0xAE2ABD89EB8C2C50, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_PRIORITY` — Native ID `0x2F2E9D7635DB0AD7` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetPriority`
/// - C++ signature: `void _UI_PROMPT_SET_PRIORITY(int p0, int p1)`
#[doc(alias = "_UI_PROMPT_SET_PRIORITY")]
#[doc(alias = "_UiPromptSetPriority")]
#[inline]
pub fn _ui_prompt_set_priority(p0: i32, p1: i32) {
    invoke(0x2F2E9D7635DB0AD7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_REGISTER_HORIZONTAL_ORIENTATION` — Native ID `0x14DD376A26BA6EA8` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetRegisterHorizontalOrientation`
/// - C++ signature: `Hash _UI_PROMPT_SET_REGISTER_HORIZONTAL_ORIENTATION()`
#[doc(alias = "_UI_PROMPT_SET_REGISTER_HORIZONTAL_ORIENTATION")]
#[doc(alias = "_UiPromptSetRegisterHorizontalOrientation")]
#[inline]
pub fn _ui_prompt_set_register_horizontal_orientation() -> Hash {
    invoke(0x14DD376A26BA6EA8, |_| {})
}

/// `HUD::_UI_PROMPT_SET_ROTATE_MODE` — Native ID `0x04C2DA7E85418F6A` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetRotateMode`
/// - C++ signature: `void _UI_PROMPT_SET_ROTATE_MODE(int p0, float p1, int p2)`
#[doc(alias = "_UI_PROMPT_SET_ROTATE_MODE")]
#[doc(alias = "_UiPromptSetRotateMode")]
#[inline]
pub fn _ui_prompt_set_rotate_mode(p0: i32, p1: f32, p2: i32) {
    invoke(0x04C2DA7E85418F6A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `HUD::_UI_PROMPT_SET_STANDARD_MODE` — Native ID `0x66888BE43399A986` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetStandardMode`
/// - C++ signature: `void _UI_PROMPT_SET_STANDARD_MODE(int p0, int p1)`
#[doc(alias = "_UI_PROMPT_SET_STANDARD_MODE")]
#[doc(alias = "_UiPromptSetStandardMode")]
#[inline]
pub fn _ui_prompt_set_standard_mode(p0: i32, p1: i32) {
    invoke(0x66888BE43399A986, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_TRANSPORT_MODE` — Native ID `0x38C599AA7891B5CA` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetTransportMode`
/// - C++ signature: `void _UI_PROMPT_SET_TRANSPORT_MODE(int p0, int p1)`
#[doc(alias = "_UI_PROMPT_SET_TRANSPORT_MODE")]
#[doc(alias = "_UiPromptSetTransportMode")]
#[inline]
pub fn _ui_prompt_set_transport_mode(p0: i32, p1: i32) {
    invoke(0x38C599AA7891B5CA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_TYPE` — Native ID `0x6406DC4E0B5A3BAF` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetType`
/// - C++ signature: `void _UI_PROMPT_SET_TYPE(int p0, int p1)`
#[doc(alias = "_UI_PROMPT_SET_TYPE")]
#[doc(alias = "_UiPromptSetType")]
#[inline]
pub fn _ui_prompt_set_type(p0: i32, p1: i32) {
    invoke(0x6406DC4E0B5A3BAF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_URGENT_PULSING_ENABLED` — Native ID `0xF70580D33A0BD711` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetUrgentPulsingEnabled`
/// - C++ signature: `void _UI_PROMPT_SET_URGENT_PULSING_ENABLED(int p0, BOOL p1)`
#[doc(alias = "_UI_PROMPT_SET_URGENT_PULSING_ENABLED")]
#[doc(alias = "_UiPromptSetUrgentPulsingEnabled")]
#[inline]
pub fn _ui_prompt_set_urgent_pulsing_enabled(p0: i32, p1: bool) {
    invoke(0xF70580D33A0BD711, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `HUD::_UI_PROMPT_SET_VISIBLE` — Native ID `0x021F8A118EDEA533` (`guide`).
///
/// - FiveM Lua alias: `_UiPromptSetVisible`
/// - C++ signature: `void _UI_PROMPT_SET_VISIBLE(int p0, BOOL p1)`
#[doc(alias = "_UI_PROMPT_SET_VISIBLE")]
#[doc(alias = "_UiPromptSetVisible")]
#[inline]
pub fn _ui_prompt_set_visible(p0: i32, p1: bool) {
    invoke(0x021F8A118EDEA533, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
