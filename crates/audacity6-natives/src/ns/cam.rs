//! GTA VI `CAM` native functions (138 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `CAM::ALLOW_MOTION_BLUR_DECAY` — Native ID `0xD1FA2EF6BD12A94F` (`corroborated`).
///
/// - FiveM Lua alias: `AllowMotionBlurDecay`
/// - C++ signature: `void ALLOW_MOTION_BLUR_DECAY(int p0, BOOL p1)`
#[doc(alias = "ALLOW_MOTION_BLUR_DECAY")]
#[doc(alias = "AllowMotionBlurDecay")]
#[inline]
pub fn allow_motion_blur_decay(p0: i32, p1: bool) {
    invoke(0xD1FA2EF6BD12A94F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::ATTACH_CAM_TO_ENTITY` — Native ID `0x904F5A6D023F2080` (`corroborated`).
///
/// - FiveM Lua alias: `AttachCamToEntity`
/// - C++ signature: `void ATTACH_CAM_TO_ENTITY(int p0, Entity p1, Vector3 p2, BOOL p3)`
#[doc(alias = "ATTACH_CAM_TO_ENTITY")]
#[doc(alias = "AttachCamToEntity")]
#[inline]
pub fn attach_cam_to_entity(p0: i32, p1: Entity, p2: Vector3, p3: bool) {
    invoke(0x904F5A6D023F2080, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CAM::ATTACH_CAM_TO_PED_BONE` — Native ID `0xB3FCDB35203E1B5B` (`corroborated`).
///
/// - FiveM Lua alias: `AttachCamToPedBone`
/// - C++ signature: `void ATTACH_CAM_TO_PED_BONE(int p0, Entity p1, int p2, Vector3 p3, BOOL p4)`
#[doc(alias = "ATTACH_CAM_TO_PED_BONE")]
#[doc(alias = "AttachCamToPedBone")]
#[inline]
pub fn attach_cam_to_ped_bone(p0: i32, p1: Entity, p2: i32, p3: Vector3, p4: bool) {
    invoke(0xB3FCDB35203E1B5B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `CAM::CREATE_CAMERA` — Native ID `0x15B993B9A8320786` (`corroborated`).
///
/// - FiveM Lua alias: `CreateCamera`
/// - C++ signature: `int CREATE_CAMERA(Hash p0, BOOL p1)`
#[doc(alias = "CREATE_CAMERA")]
#[doc(alias = "CreateCamera")]
#[inline]
pub fn create_camera(p0: Hash, p1: bool) -> i32 {
    invoke(0x15B993B9A8320786, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::CREATE_CAMERA_WITH_PARAMS` — Native ID `0xD81D29F467466460` (`corroborated`).
///
/// - FiveM Lua alias: `CreateCameraWithParams`
/// - C++ signature: `int CREATE_CAMERA_WITH_PARAMS(Hash p0, Vector3 p1, Vector3 p2, float p3, BOOL p4, int p5)`
#[doc(alias = "CREATE_CAMERA_WITH_PARAMS")]
#[doc(alias = "CreateCameraWithParams")]
#[inline]
pub fn create_camera_with_params(p0: Hash, p1: Vector3, p2: Vector3, p3: f32, p4: bool, p5: i32) -> i32 {
    invoke(0xD81D29F467466460, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `CAM::DESTROY_CAM` — Native ID `0x2802AEBAB1981F49` (`corroborated`).
///
/// - FiveM Lua alias: `DestroyCam`
/// - C++ signature: `void DESTROY_CAM(int p0, BOOL p1)`
#[doc(alias = "DESTROY_CAM")]
#[doc(alias = "DestroyCam")]
#[inline]
pub fn destroy_cam(p0: i32, p1: bool) {
    invoke(0x2802AEBAB1981F49, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::DETACH_CAM` — Native ID `0x14AA6AA9FA4BE224` (`corroborated`).
///
/// - FiveM Lua alias: `DetachCam`
/// - C++ signature: `void DETACH_CAM(int p0)`
#[doc(alias = "DETACH_CAM")]
#[doc(alias = "DetachCam")]
#[inline]
pub fn detach_cam(p0: i32) {
    invoke(0x14AA6AA9FA4BE224, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::DISABLE_CINEMATIC_SLOW_MO_THIS_UPDATE` — Native ID `0xDF8B1477D845EC92` (`inferred-medium`).
///
/// - FiveM Lua alias: `DisableCinematicSlowMoThisUpdate`
/// - C++ signature: `BOOL DISABLE_CINEMATIC_SLOW_MO_THIS_UPDATE(Entity p0)`
#[doc(alias = "DISABLE_CINEMATIC_SLOW_MO_THIS_UPDATE")]
#[doc(alias = "DisableCinematicSlowMoThisUpdate")]
#[inline]
pub fn disable_cinematic_slow_mo_this_update(p0: Entity) -> bool {
    invoke(0xDF8B1477D845EC92, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::DOES_CAM_EXIST` — Native ID `0x89B028FBEAC52BA8` (`corroborated`).
///
/// - FiveM Lua alias: `DoesCamExist`
/// - C++ signature: `BOOL DOES_CAM_EXIST(int p0)`
#[doc(alias = "DOES_CAM_EXIST")]
#[doc(alias = "DoesCamExist")]
#[inline]
pub fn does_cam_exist(p0: i32) -> bool {
    invoke(0x89B028FBEAC52BA8, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::GET_CAM_COORD` — Native ID `0xD560FCBB94ED0EE3` (`corroborated`).
///
/// - FiveM Lua alias: `GetCamCoord`
/// - C++ signature: `Vector3 GET_CAM_COORD(int p0)`
#[doc(alias = "GET_CAM_COORD")]
#[doc(alias = "GetCamCoord")]
#[inline]
pub fn get_cam_coord(p0: i32) -> Vector3 {
    invoke(0xD560FCBB94ED0EE3, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::GET_CAM_FOV` — Native ID `0xF594F09F7EFE2CD5` (`corroborated`).
///
/// - FiveM Lua alias: `GetCamFov`
/// - C++ signature: `float GET_CAM_FOV(int p0)`
#[doc(alias = "GET_CAM_FOV")]
#[doc(alias = "GetCamFov")]
#[inline]
pub fn get_cam_fov(p0: i32) -> f32 {
    invoke(0xF594F09F7EFE2CD5, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::GET_CAM_ROT` — Native ID `0xDAB18776640694A8` (`corroborated`).
///
/// - FiveM Lua alias: `GetCamRot`
/// - C++ signature: `Vector3 GET_CAM_ROT(int p0, int p1)`
#[doc(alias = "GET_CAM_ROT")]
#[doc(alias = "GetCamRot")]
#[inline]
pub fn get_cam_rot(p0: i32, p1: i32) -> Vector3 {
    invoke(0xDAB18776640694A8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::GET_FINAL_RENDERED_CAM_COORD` — Native ID `0x13D4BE90ACAD1FDA` (`corroborated`).
///
/// - FiveM Lua alias: `GetFinalRenderedCamCoord`
/// - C++ signature: `Vector3 GET_FINAL_RENDERED_CAM_COORD()`
#[doc(alias = "GET_FINAL_RENDERED_CAM_COORD")]
#[doc(alias = "GetFinalRenderedCamCoord")]
#[inline]
pub fn get_final_rendered_cam_coord() -> Vector3 {
    invoke(0x13D4BE90ACAD1FDA, |_| {})
}

/// `CAM::GET_FINAL_RENDERED_CAM_FOV` — Native ID `0xE1AF7095FB508868` (`corroborated`).
///
/// - FiveM Lua alias: `GetFinalRenderedCamFov`
/// - C++ signature: `float GET_FINAL_RENDERED_CAM_FOV()`
#[doc(alias = "GET_FINAL_RENDERED_CAM_FOV")]
#[doc(alias = "GetFinalRenderedCamFov")]
#[inline]
pub fn get_final_rendered_cam_fov() -> f32 {
    invoke(0xE1AF7095FB508868, |_| {})
}

/// `CAM::GET_FINAL_RENDERED_CAM_ROT` — Native ID `0x7A22D9359FD97A42` (`corroborated`).
///
/// - FiveM Lua alias: `GetFinalRenderedCamRot`
/// - C++ signature: `Vector3 GET_FINAL_RENDERED_CAM_ROT(int p0)`
#[doc(alias = "GET_FINAL_RENDERED_CAM_ROT")]
#[doc(alias = "GetFinalRenderedCamRot")]
#[inline]
pub fn get_final_rendered_cam_rot(p0: i32) -> Vector3 {
    invoke(0x7A22D9359FD97A42, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::GET_GAMEPLAY_CAM_COORD` — Native ID `0xF467A691A6ACDFDF` (`corroborated`).
///
/// - FiveM Lua alias: `GetGameplayCamCoord`
/// - C++ signature: `Vector3 GET_GAMEPLAY_CAM_COORD()`
#[doc(alias = "GET_GAMEPLAY_CAM_COORD")]
#[doc(alias = "GetGameplayCamCoord")]
#[inline]
pub fn get_gameplay_cam_coord() -> Vector3 {
    invoke(0xF467A691A6ACDFDF, |_| {})
}

/// `CAM::GET_GAMEPLAY_CAM_FOV` — Native ID `0x311391AF095691A5` (`corroborated`).
///
/// - FiveM Lua alias: `GetGameplayCamFov`
/// - C++ signature: `float GET_GAMEPLAY_CAM_FOV()`
#[doc(alias = "GET_GAMEPLAY_CAM_FOV")]
#[doc(alias = "GetGameplayCamFov")]
#[inline]
pub fn get_gameplay_cam_fov() -> f32 {
    invoke(0x311391AF095691A5, |_| {})
}

/// `CAM::GET_GAMEPLAY_CAM_RELATIVE_HEADING` — Native ID `0xFB7667553B540AC9` (`corroborated`).
///
/// - FiveM Lua alias: `GetGameplayCamRelativeHeading`
/// - C++ signature: `float GET_GAMEPLAY_CAM_RELATIVE_HEADING()`
#[doc(alias = "GET_GAMEPLAY_CAM_RELATIVE_HEADING")]
#[doc(alias = "GetGameplayCamRelativeHeading")]
#[inline]
pub fn get_gameplay_cam_relative_heading() -> f32 {
    invoke(0xFB7667553B540AC9, |_| {})
}

/// `CAM::GET_GAMEPLAY_CAM_RELATIVE_PITCH` — Native ID `0x57FC07D866552144` (`corroborated`).
///
/// - FiveM Lua alias: `GetGameplayCamRelativePitch`
/// - C++ signature: `float GET_GAMEPLAY_CAM_RELATIVE_PITCH()`
#[doc(alias = "GET_GAMEPLAY_CAM_RELATIVE_PITCH")]
#[doc(alias = "GetGameplayCamRelativePitch")]
#[inline]
pub fn get_gameplay_cam_relative_pitch() -> f32 {
    invoke(0x57FC07D866552144, |_| {})
}

/// `CAM::GET_GAMEPLAY_CAM_ROT` — Native ID `0xA7D6A859FDAD2D4A` (`corroborated`).
///
/// - FiveM Lua alias: `GetGameplayCamRot`
/// - C++ signature: `Vector3 GET_GAMEPLAY_CAM_ROT(int p0)`
#[doc(alias = "GET_GAMEPLAY_CAM_ROT")]
#[doc(alias = "GetGameplayCamRot")]
#[inline]
pub fn get_gameplay_cam_rot(p0: i32) -> Vector3 {
    invoke(0xA7D6A859FDAD2D4A, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::IS_AIM_CAM_ACTIVE` — Native ID `0x46F61F889670BA90` (`corroborated`).
///
/// - FiveM Lua alias: `IsAimCamActive`
/// - C++ signature: `BOOL IS_AIM_CAM_ACTIVE()`
#[doc(alias = "IS_AIM_CAM_ACTIVE")]
#[doc(alias = "IsAimCamActive")]
#[inline]
pub fn is_aim_cam_active() -> bool {
    invoke(0x46F61F889670BA90, |_| {})
}

/// `CAM::IS_CAM_ACTIVE` — Native ID `0xE7EF47199C103381` (`corroborated`).
///
/// - FiveM Lua alias: `IsCamActive`
/// - C++ signature: `BOOL IS_CAM_ACTIVE(int p0)`
#[doc(alias = "IS_CAM_ACTIVE")]
#[doc(alias = "IsCamActive")]
#[inline]
pub fn is_cam_active(p0: i32) -> bool {
    invoke(0xE7EF47199C103381, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::IS_CAM_INTERPOLATING` — Native ID `0x55E842D4A87070E3` (`corroborated`).
///
/// - FiveM Lua alias: `IsCamInterpolating`
/// - C++ signature: `BOOL IS_CAM_INTERPOLATING(int p0)`
#[doc(alias = "IS_CAM_INTERPOLATING")]
#[doc(alias = "IsCamInterpolating")]
#[inline]
pub fn is_cam_interpolating(p0: i32) -> bool {
    invoke(0x55E842D4A87070E3, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::IS_CAM_RENDERING` — Native ID `0x3AC92C60BBEA0759` (`corroborated`).
///
/// - FiveM Lua alias: `IsCamRendering`
/// - C++ signature: `BOOL IS_CAM_RENDERING(int p0)`
#[doc(alias = "IS_CAM_RENDERING")]
#[doc(alias = "IsCamRendering")]
#[inline]
pub fn is_cam_rendering(p0: i32) -> bool {
    invoke(0x3AC92C60BBEA0759, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::IS_CAM_SHAKING` — Native ID `0x28CDFEA6D114BFD4` (`corroborated`).
///
/// - FiveM Lua alias: `IsCamShaking`
/// - C++ signature: `BOOL IS_CAM_SHAKING(int p0)`
#[doc(alias = "IS_CAM_SHAKING")]
#[doc(alias = "IsCamShaking")]
#[inline]
pub fn is_cam_shaking(p0: i32) -> bool {
    invoke(0x28CDFEA6D114BFD4, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::IS_CINEMATIC_CAM_RENDERING` — Native ID `0xCE552407408387F8` (`corroborated`).
///
/// - FiveM Lua alias: `IsCinematicCamRendering`
/// - C++ signature: `BOOL IS_CINEMATIC_CAM_RENDERING()`
#[doc(alias = "IS_CINEMATIC_CAM_RENDERING")]
#[doc(alias = "IsCinematicCamRendering")]
#[inline]
pub fn is_cinematic_cam_rendering() -> bool {
    invoke(0xCE552407408387F8, |_| {})
}

/// `CAM::IS_CINEMATIC_CAM_SHAKING` — Native ID `0xD2E611B48C32DFC7` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsCinematicCamShaking`
/// - C++ signature: `BOOL IS_CINEMATIC_CAM_SHAKING()`
#[doc(alias = "IS_CINEMATIC_CAM_SHAKING")]
#[doc(alias = "IsCinematicCamShaking")]
#[inline]
pub fn is_cinematic_cam_shaking() -> bool {
    invoke(0xD2E611B48C32DFC7, |_| {})
}

/// `CAM::IS_CINEMATIC_FIRST_PERSON_VEHICLE_INTERIOR_CAM_RENDERING` — Native ID `0x7A1B32DF74B52D9A` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsCinematicFirstPersonVehicleInteriorCamRendering`
/// - C++ signature: `BOOL IS_CINEMATIC_FIRST_PERSON_VEHICLE_INTERIOR_CAM_RENDERING()`
#[doc(alias = "IS_CINEMATIC_FIRST_PERSON_VEHICLE_INTERIOR_CAM_RENDERING")]
#[doc(alias = "IsCinematicFirstPersonVehicleInteriorCamRendering")]
#[inline]
pub fn is_cinematic_first_person_vehicle_interior_cam_rendering() -> bool {
    invoke(0x7A1B32DF74B52D9A, |_| {})
}

/// `CAM::IS_CINEMATIC_IDLE_CAM_RENDERING` — Native ID `0xE140157F368C1995` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsCinematicIdleCamRendering`
/// - C++ signature: `BOOL IS_CINEMATIC_IDLE_CAM_RENDERING()`
#[doc(alias = "IS_CINEMATIC_IDLE_CAM_RENDERING")]
#[doc(alias = "IsCinematicIdleCamRendering")]
#[inline]
pub fn is_cinematic_idle_cam_rendering() -> bool {
    invoke(0xE140157F368C1995, |_| {})
}

/// `CAM::IS_FIRST_PERSON_AIM_CAM_ACTIVE` — Native ID `0xB4913DED09CECB3A` (`corroborated`).
///
/// - FiveM Lua alias: `IsFirstPersonAimCamActive`
/// - C++ signature: `BOOL IS_FIRST_PERSON_AIM_CAM_ACTIVE()`
#[doc(alias = "IS_FIRST_PERSON_AIM_CAM_ACTIVE")]
#[doc(alias = "IsFirstPersonAimCamActive")]
#[inline]
pub fn is_first_person_aim_cam_active() -> bool {
    invoke(0xB4913DED09CECB3A, |_| {})
}

/// `CAM::IS_FIRST_PERSON_CAMERA_ACTIVE` — Native ID `0xE391F2AC5DB3E2CB` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsFirstPersonCameraActive`
/// - C++ signature: `BOOL IS_FIRST_PERSON_CAMERA_ACTIVE(BOOL p0, BOOL p1, BOOL p2)`
#[doc(alias = "IS_FIRST_PERSON_CAMERA_ACTIVE")]
#[doc(alias = "IsFirstPersonCameraActive")]
#[inline]
pub fn is_first_person_camera_active(p0: bool, p1: bool, p2: bool) -> bool {
    invoke(0xE391F2AC5DB3E2CB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::IS_GAMEPLAY_CAM_LOOKING_BEHIND` — Native ID `0x02FB2A5D701F2DB0` (`corroborated`).
///
/// - FiveM Lua alias: `IsGameplayCamLookingBehind`
/// - C++ signature: `BOOL IS_GAMEPLAY_CAM_LOOKING_BEHIND()`
#[doc(alias = "IS_GAMEPLAY_CAM_LOOKING_BEHIND")]
#[doc(alias = "IsGameplayCamLookingBehind")]
#[inline]
pub fn is_gameplay_cam_looking_behind() -> bool {
    invoke(0x02FB2A5D701F2DB0, |_| {})
}

/// `CAM::IS_GAMEPLAY_CAM_RENDERING` — Native ID `0xB7CB1BED799F158E` (`corroborated`).
///
/// - FiveM Lua alias: `IsGameplayCamRendering`
/// - C++ signature: `BOOL IS_GAMEPLAY_CAM_RENDERING()`
#[doc(alias = "IS_GAMEPLAY_CAM_RENDERING")]
#[doc(alias = "IsGameplayCamRendering")]
#[inline]
pub fn is_gameplay_cam_rendering() -> bool {
    invoke(0xB7CB1BED799F158E, |_| {})
}

/// `CAM::IS_GAMEPLAY_CAM_SHAKING` — Native ID `0x5F5B241015B3A0B5` (`corroborated`).
///
/// - FiveM Lua alias: `IsGameplayCamShaking`
/// - C++ signature: `BOOL IS_GAMEPLAY_CAM_SHAKING()`
#[doc(alias = "IS_GAMEPLAY_CAM_SHAKING")]
#[doc(alias = "IsGameplayCamShaking")]
#[inline]
pub fn is_gameplay_cam_shaking() -> bool {
    invoke(0x5F5B241015B3A0B5, |_| {})
}

/// `CAM::IS_GAMEPLAY_HINT_ACTIVE` — Native ID `0xFDDC69CD2E8ECC64` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsGameplayHintActive`
/// - C++ signature: `BOOL IS_GAMEPLAY_HINT_ACTIVE()`
#[doc(alias = "IS_GAMEPLAY_HINT_ACTIVE")]
#[doc(alias = "IsGameplayHintActive")]
#[inline]
pub fn is_gameplay_hint_active() -> bool {
    invoke(0xFDDC69CD2E8ECC64, |_| {})
}

/// `CAM::IS_INTERPOLATING_FROM_SCRIPT_CAMS` — Native ID `0x138F8EF9DAEDBE35` (`corroborated`).
///
/// - FiveM Lua alias: `IsInterpolatingFromScriptCams`
/// - C++ signature: `BOOL IS_INTERPOLATING_FROM_SCRIPT_CAMS()`
#[doc(alias = "IS_INTERPOLATING_FROM_SCRIPT_CAMS")]
#[doc(alias = "IsInterpolatingFromScriptCams")]
#[inline]
pub fn is_interpolating_from_script_cams() -> bool {
    invoke(0x138F8EF9DAEDBE35, |_| {})
}

/// `CAM::IS_INTERPOLATING_TO_SCRIPT_CAMS` — Native ID `0x82BEAB87BC5462A5` (`corroborated`).
///
/// - FiveM Lua alias: `IsInterpolatingToScriptCams`
/// - C++ signature: `BOOL IS_INTERPOLATING_TO_SCRIPT_CAMS()`
#[doc(alias = "IS_INTERPOLATING_TO_SCRIPT_CAMS")]
#[doc(alias = "IsInterpolatingToScriptCams")]
#[inline]
pub fn is_interpolating_to_script_cams() -> bool {
    invoke(0x82BEAB87BC5462A5, |_| {})
}

/// `CAM::IS_SCREEN_FADED_IN` — Native ID `0x0430B50DC8065BD9` (`corroborated`).
///
/// - FiveM Lua alias: `IsScreenFadedIn`
/// - C++ signature: `BOOL IS_SCREEN_FADED_IN()`
#[doc(alias = "IS_SCREEN_FADED_IN")]
#[doc(alias = "IsScreenFadedIn")]
#[inline]
pub fn is_screen_faded_in() -> bool {
    invoke(0x0430B50DC8065BD9, |_| {})
}

/// `CAM::IS_SCREEN_FADED_OUT` — Native ID `0x20D007B80AB8D37F` (`corroborated`).
///
/// - FiveM Lua alias: `IsScreenFadedOut`
/// - C++ signature: `BOOL IS_SCREEN_FADED_OUT()`
#[doc(alias = "IS_SCREEN_FADED_OUT")]
#[doc(alias = "IsScreenFadedOut")]
#[inline]
pub fn is_screen_faded_out() -> bool {
    invoke(0x20D007B80AB8D37F, |_| {})
}

/// `CAM::IS_SCREEN_FADING_IN` — Native ID `0x005D10DBF313339C` (`corroborated`).
///
/// - FiveM Lua alias: `IsScreenFadingIn`
/// - C++ signature: `BOOL IS_SCREEN_FADING_IN()`
#[doc(alias = "IS_SCREEN_FADING_IN")]
#[doc(alias = "IsScreenFadingIn")]
#[inline]
pub fn is_screen_fading_in() -> bool {
    invoke(0x005D10DBF313339C, |_| {})
}

/// `CAM::IS_SCREEN_FADING_OUT` — Native ID `0x184772FFFD0C6410` (`corroborated`).
///
/// - FiveM Lua alias: `IsScreenFadingOut`
/// - C++ signature: `BOOL IS_SCREEN_FADING_OUT()`
#[doc(alias = "IS_SCREEN_FADING_OUT")]
#[doc(alias = "IsScreenFadingOut")]
#[inline]
pub fn is_screen_fading_out() -> bool {
    invoke(0x184772FFFD0C6410, |_| {})
}

/// `CAM::IS_SCRIPT_GLOBAL_SHAKING` — Native ID `0x37FE7726C15C4CAF` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsScriptGlobalShaking`
/// - C++ signature: `BOOL IS_SCRIPT_GLOBAL_SHAKING()`
#[doc(alias = "IS_SCRIPT_GLOBAL_SHAKING")]
#[doc(alias = "IsScriptGlobalShaking")]
#[inline]
pub fn is_script_global_shaking() -> bool {
    invoke(0x37FE7726C15C4CAF, |_| {})
}

/// `CAM::IS_SPHERE_VISIBLE` — Native ID `0x05D67639D16BE4A0` (`corroborated`).
///
/// - FiveM Lua alias: `IsSphereVisible`
/// - C++ signature: `BOOL IS_SPHERE_VISIBLE(Vector3 p0, float p1)`
#[doc(alias = "IS_SPHERE_VISIBLE")]
#[doc(alias = "IsSphereVisible")]
#[inline]
pub fn is_sphere_visible(p0: Vector3, p1: f32) -> bool {
    invoke(0x05D67639D16BE4A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::POINT_CAM_AT_COORD` — Native ID `0xE3C5BF3D6B74C6CB` (`corroborated`).
///
/// - FiveM Lua alias: `PointCamAtCoord`
/// - C++ signature: `void POINT_CAM_AT_COORD(int p0, Vector3 p1)`
#[doc(alias = "POINT_CAM_AT_COORD")]
#[doc(alias = "PointCamAtCoord")]
#[inline]
pub fn point_cam_at_coord(p0: i32, p1: Vector3) {
    invoke(0xE3C5BF3D6B74C6CB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::POINT_CAM_AT_ENTITY` — Native ID `0xF8B2C59E03D79819` (`corroborated`).
///
/// - FiveM Lua alias: `PointCamAtEntity`
/// - C++ signature: `void POINT_CAM_AT_ENTITY(int p0, Entity p1, Vector3 p2, BOOL p3)`
#[doc(alias = "POINT_CAM_AT_ENTITY")]
#[doc(alias = "PointCamAtEntity")]
#[inline]
pub fn point_cam_at_entity(p0: i32, p1: Entity, p2: Vector3, p3: bool) {
    invoke(0xF8B2C59E03D79819, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CAM::POINT_CAM_AT_PED_BONE` — Native ID `0x631C84D85C0A271F` (`inferred-high`).
///
/// - FiveM Lua alias: `PointCamAtPedBone`
/// - C++ signature: `void POINT_CAM_AT_PED_BONE(int p0, Entity p1, int p2, Vector3 p3, BOOL p4)`
#[doc(alias = "POINT_CAM_AT_PED_BONE")]
#[doc(alias = "PointCamAtPedBone")]
#[inline]
pub fn point_cam_at_ped_bone(p0: i32, p1: Entity, p2: i32, p3: Vector3, p4: bool) {
    invoke(0x631C84D85C0A271F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `CAM::RENDER_SCRIPT_CAMS` — Native ID `0x1B6BD1B0CCD7EE98` (`corroborated`).
///
/// - FiveM Lua alias: `RenderScriptCams`
/// - C++ signature: `void RENDER_SCRIPT_CAMS(BOOL p0, BOOL p1, int p2, BOOL p3, BOOL p4, int p5)`
#[doc(alias = "RENDER_SCRIPT_CAMS")]
#[doc(alias = "RenderScriptCams")]
#[inline]
pub fn render_script_cams(p0: bool, p1: bool, p2: i32, p3: bool, p4: bool, p5: i32) {
    invoke(0x1B6BD1B0CCD7EE98, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `CAM::SET_CAM_ACTIVE` — Native ID `0x9EC7FF3778D6A435` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamActive`
/// - C++ signature: `void SET_CAM_ACTIVE(int p0, BOOL p1)`
#[doc(alias = "SET_CAM_ACTIVE")]
#[doc(alias = "SetCamActive")]
#[inline]
pub fn set_cam_active(p0: i32, p1: bool) {
    invoke(0x9EC7FF3778D6A435, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::SET_CAM_ACTIVE_WITH_INTERP` — Native ID `0x783E537074EA51D6` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamActiveWithInterp`
/// - C++ signature: `void SET_CAM_ACTIVE_WITH_INTERP(int p0, int p1, int p2, int p3, int p4)`
#[doc(alias = "SET_CAM_ACTIVE_WITH_INTERP")]
#[doc(alias = "SetCamActiveWithInterp")]
#[inline]
pub fn set_cam_active_with_interp(p0: i32, p1: i32, p2: i32, p3: i32, p4: i32) {
    invoke(0x783E537074EA51D6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `CAM::SET_CAM_CONTROLS_MINI_MAP_HEADING` — Native ID `0x59FFED67E470C31A` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamControlsMiniMapHeading`
/// - C++ signature: `void SET_CAM_CONTROLS_MINI_MAP_HEADING(int p0, BOOL p1)`
#[doc(alias = "SET_CAM_CONTROLS_MINI_MAP_HEADING")]
#[doc(alias = "SetCamControlsMiniMapHeading")]
#[inline]
pub fn set_cam_controls_mini_map_heading(p0: i32, p1: bool) {
    invoke(0x59FFED67E470C31A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::SET_CAM_COORD` — Native ID `0x611B6219061182BE` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamCoord`
/// - C++ signature: `void SET_CAM_COORD(int p0, Vector3 p1, BOOL p2)`
#[doc(alias = "SET_CAM_COORD")]
#[doc(alias = "SetCamCoord")]
#[inline]
pub fn set_cam_coord(p0: i32, p1: Vector3, p2: bool) {
    invoke(0x611B6219061182BE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::SET_CAM_FAR_CLIP` — Native ID `0x09CFDEEEA1CD7E84` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamFarClip`
/// - C++ signature: `void SET_CAM_FAR_CLIP(int p0, float p1)`
#[doc(alias = "SET_CAM_FAR_CLIP")]
#[doc(alias = "SetCamFarClip")]
#[inline]
pub fn set_cam_far_clip(p0: i32, p1: f32) {
    invoke(0x09CFDEEEA1CD7E84, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::SET_CAM_FOV` — Native ID `0x77262BD6D89991A6` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamFov`
/// - C++ signature: `void SET_CAM_FOV(int p0, float p1)`
#[doc(alias = "SET_CAM_FOV")]
#[doc(alias = "SetCamFov")]
#[inline]
pub fn set_cam_fov(p0: i32, p1: f32) {
    invoke(0x77262BD6D89991A6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::SET_CAM_MOTION_BLUR_STRENGTH` — Native ID `0x9BE7E061BA0276EC` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamMotionBlurStrength`
/// - C++ signature: `void SET_CAM_MOTION_BLUR_STRENGTH(int p0, float p1)`
#[doc(alias = "SET_CAM_MOTION_BLUR_STRENGTH")]
#[doc(alias = "SetCamMotionBlurStrength")]
#[inline]
pub fn set_cam_motion_blur_strength(p0: i32, p1: f32) {
    invoke(0x9BE7E061BA0276EC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::SET_CAM_NEAR_CLIP` — Native ID `0x8D59EC9B56DBFD7D` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamNearClip`
/// - C++ signature: `void SET_CAM_NEAR_CLIP(int p0, float p1)`
#[doc(alias = "SET_CAM_NEAR_CLIP")]
#[doc(alias = "SetCamNearClip")]
#[inline]
pub fn set_cam_near_clip(p0: i32, p1: f32) {
    invoke(0x8D59EC9B56DBFD7D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::SET_CAM_PARAMS` — Native ID `0x47C2B2F55B844000` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamParams`
/// - C++ signature: `void SET_CAM_PARAMS(int p0, Vector3 p1, Vector3 p2, float p3, int p4, int p5, int p6, int p7, BOOL p8, BOOL p9)`
#[doc(alias = "SET_CAM_PARAMS")]
#[doc(alias = "SetCamParams")]
#[inline]
pub fn set_cam_params(p0: i32, p1: Vector3, p2: Vector3, p3: f32, p4: i32, p5: i32, p6: i32, p7: i32, p8: bool, p9: bool) {
    invoke(0x47C2B2F55B844000, |args| {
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
    })
}

/// `CAM::SET_CAM_ROT` — Native ID `0xF52878E69C20597E` (`corroborated`).
///
/// - FiveM Lua alias: `SetCamRot`
/// - C++ signature: `void SET_CAM_ROT(int p0, Vector3 p1, int p2, BOOL p3)`
#[doc(alias = "SET_CAM_ROT")]
#[doc(alias = "SetCamRot")]
#[inline]
pub fn set_cam_rot(p0: i32, p1: Vector3, p2: i32, p3: bool) {
    invoke(0xF52878E69C20597E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CAM::SET_GAMEPLAY_CAM_SHAKE_AMPLITUDE` — Native ID `0x3B5BB7C7A8F1CA0A` (`corroborated`).
///
/// - FiveM Lua alias: `SetGameplayCamShakeAmplitude`
/// - C++ signature: `void SET_GAMEPLAY_CAM_SHAKE_AMPLITUDE(float p0)`
#[doc(alias = "SET_GAMEPLAY_CAM_SHAKE_AMPLITUDE")]
#[doc(alias = "SetGameplayCamShakeAmplitude")]
#[inline]
pub fn set_gameplay_cam_shake_amplitude(p0: f32) {
    invoke(0x3B5BB7C7A8F1CA0A, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::SHAKE_CAM` — Native ID `0x2FAF2B180658430A` (`corroborated`).
///
/// - FiveM Lua alias: `ShakeCam`
/// - C++ signature: `void SHAKE_CAM(int p0, int p1, float p2)`
#[doc(alias = "SHAKE_CAM")]
#[doc(alias = "ShakeCam")]
#[inline]
pub fn shake_cam(p0: i32, p1: i32, p2: f32) {
    invoke(0x2FAF2B180658430A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::SHAKE_CINEMATIC_CAM` — Native ID `0x5C4C3EF3514BE106` (`inferred-high`).
///
/// - FiveM Lua alias: `ShakeCinematicCam`
/// - C++ signature: `void SHAKE_CINEMATIC_CAM(int p0, float p1)`
#[doc(alias = "SHAKE_CINEMATIC_CAM")]
#[doc(alias = "ShakeCinematicCam")]
#[inline]
pub fn shake_cinematic_cam(p0: i32, p1: f32) {
    invoke(0x5C4C3EF3514BE106, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::SHAKE_GAMEPLAY_CAM` — Native ID `0xAFADFAD6264CE4B9` (`corroborated`).
///
/// - FiveM Lua alias: `ShakeGameplayCam`
/// - C++ signature: `void SHAKE_GAMEPLAY_CAM(int p0, float p1)`
#[doc(alias = "SHAKE_GAMEPLAY_CAM")]
#[doc(alias = "ShakeGameplayCam")]
#[inline]
pub fn shake_gameplay_cam(p0: i32, p1: f32) {
    invoke(0xAFADFAD6264CE4B9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::STOP_CAM_POINTING` — Native ID `0xCA838E0E35E4CF5C` (`corroborated`).
///
/// - FiveM Lua alias: `StopCamPointing`
/// - C++ signature: `void STOP_CAM_POINTING(int p0)`
#[doc(alias = "STOP_CAM_POINTING")]
#[doc(alias = "StopCamPointing")]
#[inline]
pub fn stop_cam_pointing(p0: i32) {
    invoke(0xCA838E0E35E4CF5C, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::STOP_CAM_SHAKING` — Native ID `0x8F99EB4F48733B4B` (`corroborated`).
///
/// - FiveM Lua alias: `StopCamShaking`
/// - C++ signature: `void STOP_CAM_SHAKING(int p0, BOOL p1)`
#[doc(alias = "STOP_CAM_SHAKING")]
#[doc(alias = "StopCamShaking")]
#[inline]
pub fn stop_cam_shaking(p0: i32, p1: bool) {
    invoke(0x8F99EB4F48733B4B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::STOP_GAMEPLAY_CAM_SHAKING` — Native ID `0x6F049A061F21BC2D` (`corroborated`).
///
/// - FiveM Lua alias: `StopGameplayCamShaking`
/// - C++ signature: `void STOP_GAMEPLAY_CAM_SHAKING(BOOL p0)`
#[doc(alias = "STOP_GAMEPLAY_CAM_SHAKING")]
#[doc(alias = "StopGameplayCamShaking")]
#[inline]
pub fn stop_gameplay_cam_shaking(p0: bool) {
    invoke(0x6F049A061F21BC2D, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::STOP_RENDERING_SCRIPT_CAMS_USING_CATCH_UP` — Native ID `0x30F1AEAC73838008` (`corroborated`).
///
/// - FiveM Lua alias: `StopRenderingScriptCamsUsingCatchUp`
/// - C++ signature: `void STOP_RENDERING_SCRIPT_CAMS_USING_CATCH_UP(BOOL p0, float p1, int p2, BOOL p3)`
#[doc(alias = "STOP_RENDERING_SCRIPT_CAMS_USING_CATCH_UP")]
#[doc(alias = "StopRenderingScriptCamsUsingCatchUp")]
#[inline]
pub fn stop_rendering_script_cams_using_catch_up(p0: bool, p1: f32, p2: i32, p3: bool) {
    invoke(0x30F1AEAC73838008, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CAM::_0x0AA7656EB23C0C68` — Native ID `0x0AA7656EB23C0C68` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0AA7656EB23C0C68`
/// - C++ signature: `void _0x0AA7656EB23C0C68()`
#[doc(alias = "_0x0AA7656EB23C0C68")]
#[doc(alias = "N_0x0AA7656EB23C0C68")]
#[inline]
pub fn _0x0aa7656eb23c0c68() {
    invoke(0x0AA7656EB23C0C68, |_| {})
}

/// `CAM::_0x0F64267B5E4B98B2` — Native ID `0x0F64267B5E4B98B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0F64267B5E4B98B2`
/// - C++ signature: `void _0x0F64267B5E4B98B2(int p0)`
#[doc(alias = "_0x0F64267B5E4B98B2")]
#[doc(alias = "N_0x0F64267B5E4B98B2")]
#[inline]
pub fn _0x0f64267b5e4b98b2(p0: i32) {
    invoke(0x0F64267B5E4B98B2, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x16BDCCE79127C2CE` — Native ID `0x16BDCCE79127C2CE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x16BDCCE79127C2CE`
/// - C++ signature: `void _0x16BDCCE79127C2CE(int p0, Entity p1)`
#[doc(alias = "_0x16BDCCE79127C2CE")]
#[doc(alias = "N_0x16BDCCE79127C2CE")]
#[inline]
pub fn _0x16bdcce79127c2ce(p0: i32, p1: Entity) {
    invoke(0x16BDCCE79127C2CE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_0x19A22EB794602C16` — Native ID `0x19A22EB794602C16` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x19A22EB794602C16`
/// - C++ signature: `void _0x19A22EB794602C16(float p0, float p1)`
#[doc(alias = "_0x19A22EB794602C16")]
#[doc(alias = "N_0x19A22EB794602C16")]
#[inline]
pub fn _0x19a22eb794602c16(p0: f32, p1: f32) {
    invoke(0x19A22EB794602C16, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_0x1E39988B8EE0911D` — Native ID `0x1E39988B8EE0911D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1E39988B8EE0911D`
/// - C++ signature: `int _0x1E39988B8EE0911D()`
#[doc(alias = "_0x1E39988B8EE0911D")]
#[doc(alias = "N_0x1E39988B8EE0911D")]
#[inline]
pub fn _0x1e39988b8ee0911d() -> i32 {
    invoke(0x1E39988B8EE0911D, |_| {})
}

/// `CAM::_0x20EC7702F599BCE0` — Native ID `0x20EC7702F599BCE0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x20EC7702F599BCE0`
/// - C++ signature: `void _0x20EC7702F599BCE0(Any p0, float p1, BOOL p2)`
#[doc(alias = "_0x20EC7702F599BCE0")]
#[doc(alias = "N_0x20EC7702F599BCE0")]
#[inline]
pub fn _0x20ec7702f599bce0(p0: Any, p1: f32, p2: bool) {
    invoke(0x20EC7702F599BCE0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_0x2CA5AF396475846F` — Native ID `0x2CA5AF396475846F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2CA5AF396475846F`
/// - C++ signature: `BOOL _0x2CA5AF396475846F(int p0)`
#[doc(alias = "_0x2CA5AF396475846F")]
#[doc(alias = "N_0x2CA5AF396475846F")]
#[inline]
pub fn _0x2ca5af396475846f(p0: i32) -> bool {
    invoke(0x2CA5AF396475846F, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x2FD87D99797956E1` — Native ID `0x2FD87D99797956E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2FD87D99797956E1`
/// - C++ signature: `void _0x2FD87D99797956E1(BOOL p0)`
#[doc(alias = "_0x2FD87D99797956E1")]
#[doc(alias = "N_0x2FD87D99797956E1")]
#[inline]
pub fn _0x2fd87d99797956e1(p0: bool) {
    invoke(0x2FD87D99797956E1, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x3348F633E2487727` — Native ID `0x3348F633E2487727` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3348F633E2487727`
/// - C++ signature: `void _0x3348F633E2487727(int p0, BOOL p1)`
#[doc(alias = "_0x3348F633E2487727")]
#[doc(alias = "N_0x3348F633E2487727")]
#[inline]
pub fn _0x3348f633e2487727(p0: i32, p1: bool) {
    invoke(0x3348F633E2487727, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_0x395269F19E3F424E` — Native ID `0x395269F19E3F424E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x395269F19E3F424E`
/// - C++ signature: `void _0x395269F19E3F424E(Any p0, BOOL p1, int p2, int p3, int p4)`
#[doc(alias = "_0x395269F19E3F424E")]
#[doc(alias = "N_0x395269F19E3F424E")]
#[inline]
pub fn _0x395269f19e3f424e(p0: Any, p1: bool, p2: i32, p3: i32, p4: i32) {
    invoke(0x395269F19E3F424E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `CAM::_0x3AE90DD31506F196` — Native ID `0x3AE90DD31506F196` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3AE90DD31506F196`
/// - C++ signature: `void _0x3AE90DD31506F196(int p0, float p1)`
#[doc(alias = "_0x3AE90DD31506F196")]
#[doc(alias = "N_0x3AE90DD31506F196")]
#[inline]
pub fn _0x3ae90dd31506f196(p0: i32, p1: f32) {
    invoke(0x3AE90DD31506F196, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_0x3B63083E829E8335` — Native ID `0x3B63083E829E8335` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3B63083E829E8335`
/// - C++ signature: `void _0x3B63083E829E8335(Any p0)`
#[doc(alias = "_0x3B63083E829E8335")]
#[doc(alias = "N_0x3B63083E829E8335")]
#[inline]
pub fn _0x3b63083e829e8335(p0: Any) {
    invoke(0x3B63083E829E8335, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x3CE0D06D17E5230F` — Native ID `0x3CE0D06D17E5230F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3CE0D06D17E5230F`
/// - C++ signature: `void _0x3CE0D06D17E5230F(Any p0, float p1, BOOL p2)`
#[doc(alias = "_0x3CE0D06D17E5230F")]
#[doc(alias = "N_0x3CE0D06D17E5230F")]
#[inline]
pub fn _0x3ce0d06d17e5230f(p0: Any, p1: f32, p2: bool) {
    invoke(0x3CE0D06D17E5230F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_0x3D5707022479A126` — Native ID `0x3D5707022479A126` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3D5707022479A126`
/// - C++ signature: `BOOL _0x3D5707022479A126()`
#[doc(alias = "_0x3D5707022479A126")]
#[doc(alias = "N_0x3D5707022479A126")]
#[inline]
pub fn _0x3d5707022479a126() -> bool {
    invoke(0x3D5707022479A126, |_| {})
}

/// `CAM::_0x4772AFEDF55520CC` — Native ID `0x4772AFEDF55520CC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4772AFEDF55520CC`
/// - C++ signature: `BOOL _0x4772AFEDF55520CC()`
#[doc(alias = "_0x4772AFEDF55520CC")]
#[doc(alias = "N_0x4772AFEDF55520CC")]
#[inline]
pub fn _0x4772afedf55520cc() -> bool {
    invoke(0x4772AFEDF55520CC, |_| {})
}

/// `CAM::_0x47ED6DBD9052004A` — Native ID `0x47ED6DBD9052004A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x47ED6DBD9052004A`
/// - C++ signature: `void _0x47ED6DBD9052004A(Any p0, float p1, BOOL p2)`
#[doc(alias = "_0x47ED6DBD9052004A")]
#[doc(alias = "N_0x47ED6DBD9052004A")]
#[inline]
pub fn _0x47ed6dbd9052004a(p0: Any, p1: f32, p2: bool) {
    invoke(0x47ED6DBD9052004A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_0x48850716AEC19525` — Native ID `0x48850716AEC19525` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48850716AEC19525`
/// - C++ signature: `Any _0x48850716AEC19525()`
#[doc(alias = "_0x48850716AEC19525")]
#[doc(alias = "N_0x48850716AEC19525")]
#[inline]
pub fn _0x48850716aec19525() -> Any {
    invoke(0x48850716AEC19525, |_| {})
}

/// `CAM::_0x4AFC387AA4203167` — Native ID `0x4AFC387AA4203167` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4AFC387AA4203167`
/// - C++ signature: `void _0x4AFC387AA4203167()`
#[doc(alias = "_0x4AFC387AA4203167")]
#[doc(alias = "N_0x4AFC387AA4203167")]
#[inline]
pub fn _0x4afc387aa4203167() {
    invoke(0x4AFC387AA4203167, |_| {})
}

/// `CAM::_0x4CEEDCC24AA10604` — Native ID `0x4CEEDCC24AA10604` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4CEEDCC24AA10604`
/// - C++ signature: `void _0x4CEEDCC24AA10604(int p0, int p1, int p2)`
#[doc(alias = "_0x4CEEDCC24AA10604")]
#[doc(alias = "N_0x4CEEDCC24AA10604")]
#[inline]
pub fn _0x4ceedcc24aa10604(p0: i32, p1: i32, p2: i32) {
    invoke(0x4CEEDCC24AA10604, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_0x4EEA37250E2A1346` — Native ID `0x4EEA37250E2A1346` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4EEA37250E2A1346`
/// - C++ signature: `int _0x4EEA37250E2A1346(int p0)`
#[doc(alias = "_0x4EEA37250E2A1346")]
#[doc(alias = "N_0x4EEA37250E2A1346")]
#[inline]
pub fn _0x4eea37250e2a1346(p0: i32) -> i32 {
    invoke(0x4EEA37250E2A1346, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x5372511E1F717AFE` — Native ID `0x5372511E1F717AFE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5372511E1F717AFE`
/// - C++ signature: `void _0x5372511E1F717AFE(Any p0, float p1, BOOL p2, Vector3 p3)`
#[doc(alias = "_0x5372511E1F717AFE")]
#[doc(alias = "N_0x5372511E1F717AFE")]
#[inline]
pub fn _0x5372511e1f717afe(p0: Any, p1: f32, p2: bool, p3: Vector3) {
    invoke(0x5372511E1F717AFE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CAM::_0x560B2C8F98982057` — Native ID `0x560B2C8F98982057` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x560B2C8F98982057`
/// - C++ signature: `void _0x560B2C8F98982057(Any p0, float p1, BOOL p2, Vector3 p3)`
#[doc(alias = "_0x560B2C8F98982057")]
#[doc(alias = "N_0x560B2C8F98982057")]
#[inline]
pub fn _0x560b2c8f98982057(p0: Any, p1: f32, p2: bool, p3: Vector3) {
    invoke(0x560B2C8F98982057, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CAM::_0x57A5A5F896D33466` — Native ID `0x57A5A5F896D33466` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x57A5A5F896D33466`
/// - C++ signature: `void _0x57A5A5F896D33466()`
#[doc(alias = "_0x57A5A5F896D33466")]
#[doc(alias = "N_0x57A5A5F896D33466")]
#[inline]
pub fn _0x57a5a5f896d33466() {
    invoke(0x57A5A5F896D33466, |_| {})
}

/// `CAM::_0x5C1AA3DF0CD60C71` — Native ID `0x5C1AA3DF0CD60C71` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5C1AA3DF0CD60C71`
/// - C++ signature: `float _0x5C1AA3DF0CD60C71()`
#[doc(alias = "_0x5C1AA3DF0CD60C71")]
#[doc(alias = "N_0x5C1AA3DF0CD60C71")]
#[inline]
pub fn _0x5c1aa3df0cd60c71() -> f32 {
    invoke(0x5C1AA3DF0CD60C71, |_| {})
}

/// `CAM::_0x5D51AD41BD033BA8` — Native ID `0x5D51AD41BD033BA8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5D51AD41BD033BA8`
/// - C++ signature: `BOOL _0x5D51AD41BD033BA8(int p0)`
#[doc(alias = "_0x5D51AD41BD033BA8")]
#[doc(alias = "N_0x5D51AD41BD033BA8")]
#[inline]
pub fn _0x5d51ad41bd033ba8(p0: i32) -> bool {
    invoke(0x5D51AD41BD033BA8, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x6412EED4713A26E5` — Native ID `0x6412EED4713A26E5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6412EED4713A26E5`
/// - C++ signature: `BOOL _0x6412EED4713A26E5(Any p0)`
#[doc(alias = "_0x6412EED4713A26E5")]
#[doc(alias = "N_0x6412EED4713A26E5")]
#[inline]
pub fn _0x6412eed4713a26e5(p0: Any) -> bool {
    invoke(0x6412EED4713A26E5, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x6A7450138E6A4C29` — Native ID `0x6A7450138E6A4C29` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6A7450138E6A4C29`
/// - C++ signature: `void _0x6A7450138E6A4C29()`
#[doc(alias = "_0x6A7450138E6A4C29")]
#[doc(alias = "N_0x6A7450138E6A4C29")]
#[inline]
pub fn _0x6a7450138e6a4c29() {
    invoke(0x6A7450138E6A4C29, |_| {})
}

/// `CAM::_0x6BA55EF6A2A154F5` — Native ID `0x6BA55EF6A2A154F5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6BA55EF6A2A154F5`
/// - C++ signature: `BOOL _0x6BA55EF6A2A154F5()`
#[doc(alias = "_0x6BA55EF6A2A154F5")]
#[doc(alias = "N_0x6BA55EF6A2A154F5")]
#[inline]
pub fn _0x6ba55ef6a2a154f5() -> bool {
    invoke(0x6BA55EF6A2A154F5, |_| {})
}

/// `CAM::_0x6E4F3215992D8BC6` — Native ID `0x6E4F3215992D8BC6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6E4F3215992D8BC6`
/// - C++ signature: `int _0x6E4F3215992D8BC6()`
#[doc(alias = "_0x6E4F3215992D8BC6")]
#[doc(alias = "N_0x6E4F3215992D8BC6")]
#[inline]
pub fn _0x6e4f3215992d8bc6() -> i32 {
    invoke(0x6E4F3215992D8BC6, |_| {})
}

/// `CAM::_0x79066333149CF13C` — Native ID `0x79066333149CF13C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x79066333149CF13C`
/// - C++ signature: `int _0x79066333149CF13C(Entity p0, BOOL p1, BOOL p2, int p3)`
#[doc(alias = "_0x79066333149CF13C")]
#[doc(alias = "N_0x79066333149CF13C")]
#[inline]
pub fn _0x79066333149cf13c(p0: Entity, p1: bool, p2: bool, p3: i32) -> i32 {
    invoke(0x79066333149CF13C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CAM::_0x808588301E24E772` — Native ID `0x808588301E24E772` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x808588301E24E772`
/// - C++ signature: `void _0x808588301E24E772(BOOL p0)`
#[doc(alias = "_0x808588301E24E772")]
#[doc(alias = "N_0x808588301E24E772")]
#[inline]
pub fn _0x808588301e24e772(p0: bool) {
    invoke(0x808588301E24E772, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x817B0652BB38D9C2` — Native ID `0x817B0652BB38D9C2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x817B0652BB38D9C2`
/// - C++ signature: `void _0x817B0652BB38D9C2(int p0)`
#[doc(alias = "_0x817B0652BB38D9C2")]
#[doc(alias = "N_0x817B0652BB38D9C2")]
#[inline]
pub fn _0x817b0652bb38d9c2(p0: i32) {
    invoke(0x817B0652BB38D9C2, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x82206BF62D26A401` — Native ID `0x82206BF62D26A401` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x82206BF62D26A401`
/// - C++ signature: `BOOL _0x82206BF62D26A401(Entity p0)`
#[doc(alias = "_0x82206BF62D26A401")]
#[doc(alias = "N_0x82206BF62D26A401")]
#[inline]
pub fn _0x82206bf62d26a401(p0: Entity) -> bool {
    invoke(0x82206BF62D26A401, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x85CF5CC01E0013D5` — Native ID `0x85CF5CC01E0013D5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x85CF5CC01E0013D5`
/// - C++ signature: `Any _0x85CF5CC01E0013D5(int p0, Any p1)`
#[doc(alias = "_0x85CF5CC01E0013D5")]
#[doc(alias = "N_0x85CF5CC01E0013D5")]
#[inline]
pub fn _0x85cf5cc01e0013d5(p0: i32, p1: Any) -> Any {
    invoke(0x85CF5CC01E0013D5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_0x8F268E053AB28017` — Native ID `0x8F268E053AB28017` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F268E053AB28017`
/// - C++ signature: `Entity _0x8F268E053AB28017(int p0)`
#[doc(alias = "_0x8F268E053AB28017")]
#[doc(alias = "N_0x8F268E053AB28017")]
#[inline]
pub fn _0x8f268e053ab28017(p0: i32) -> Entity {
    invoke(0x8F268E053AB28017, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x8F2AF5909D142522` — Native ID `0x8F2AF5909D142522` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F2AF5909D142522`
/// - C++ signature: `float _0x8F2AF5909D142522()`
#[doc(alias = "_0x8F2AF5909D142522")]
#[doc(alias = "N_0x8F2AF5909D142522")]
#[inline]
pub fn _0x8f2af5909d142522() -> f32 {
    invoke(0x8F2AF5909D142522, |_| {})
}

/// `CAM::_0x91F71D5FF7D9FD87` — Native ID `0x91F71D5FF7D9FD87` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x91F71D5FF7D9FD87`
/// - C++ signature: `BOOL _0x91F71D5FF7D9FD87(int p0, Entity p1, int p2)`
#[doc(alias = "_0x91F71D5FF7D9FD87")]
#[doc(alias = "N_0x91F71D5FF7D9FD87")]
#[inline]
pub fn _0x91f71d5ff7d9fd87(p0: i32, p1: Entity, p2: i32) -> bool {
    invoke(0x91F71D5FF7D9FD87, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_0x9302CBE369889FFA` — Native ID `0x9302CBE369889FFA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9302CBE369889FFA`
/// - C++ signature: `void _0x9302CBE369889FFA(int p0)`
#[doc(alias = "_0x9302CBE369889FFA")]
#[doc(alias = "N_0x9302CBE369889FFA")]
#[inline]
pub fn _0x9302cbe369889ffa(p0: i32) {
    invoke(0x9302CBE369889FFA, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x94072A1041DC457F` — Native ID `0x94072A1041DC457F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x94072A1041DC457F`
/// - C++ signature: `Any _0x94072A1041DC457F(int p0, Any p1)`
#[doc(alias = "_0x94072A1041DC457F")]
#[doc(alias = "N_0x94072A1041DC457F")]
#[inline]
pub fn _0x94072a1041dc457f(p0: i32, p1: Any) -> Any {
    invoke(0x94072A1041DC457F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_0x95941094E5DD8264` — Native ID `0x95941094E5DD8264` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x95941094E5DD8264`
/// - C++ signature: `void _0x95941094E5DD8264()`
#[doc(alias = "_0x95941094E5DD8264")]
#[doc(alias = "N_0x95941094E5DD8264")]
#[inline]
pub fn _0x95941094e5dd8264() {
    invoke(0x95941094E5DD8264, |_| {})
}

/// `CAM::_0x99F2649F4A35382E` — Native ID `0x99F2649F4A35382E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x99F2649F4A35382E`
/// - C++ signature: `Entity _0x99F2649F4A35382E(int p0)`
#[doc(alias = "_0x99F2649F4A35382E")]
#[doc(alias = "N_0x99F2649F4A35382E")]
#[inline]
pub fn _0x99f2649f4a35382e(p0: i32) -> Entity {
    invoke(0x99F2649F4A35382E, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0x9F423A432B425A7F` — Native ID `0x9F423A432B425A7F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9F423A432B425A7F`
/// - C++ signature: `Hash _0x9F423A432B425A7F(int p0)`
#[doc(alias = "_0x9F423A432B425A7F")]
#[doc(alias = "N_0x9F423A432B425A7F")]
#[inline]
pub fn _0x9f423a432b425a7f(p0: i32) -> Hash {
    invoke(0x9F423A432B425A7F, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xA26E871147659F51` — Native ID `0xA26E871147659F51` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA26E871147659F51`
/// - C++ signature: `float _0xA26E871147659F51(int p0)`
#[doc(alias = "_0xA26E871147659F51")]
#[doc(alias = "N_0xA26E871147659F51")]
#[inline]
pub fn _0xa26e871147659f51(p0: i32) -> f32 {
    invoke(0xA26E871147659F51, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xA2A64F95E82383DD` — Native ID `0xA2A64F95E82383DD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA2A64F95E82383DD`
/// - C++ signature: `void _0xA2A64F95E82383DD(Any p0)`
#[doc(alias = "_0xA2A64F95E82383DD")]
#[doc(alias = "N_0xA2A64F95E82383DD")]
#[inline]
pub fn _0xa2a64f95e82383dd(p0: Any) {
    invoke(0xA2A64F95E82383DD, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xAAAFF85ECD474B49` — Native ID `0xAAAFF85ECD474B49` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAAAFF85ECD474B49`
/// - C++ signature: `void _0xAAAFF85ECD474B49(Any p0)`
#[doc(alias = "_0xAAAFF85ECD474B49")]
#[doc(alias = "N_0xAAAFF85ECD474B49")]
#[inline]
pub fn _0xaaaff85ecd474b49(p0: Any) {
    invoke(0xAAAFF85ECD474B49, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xB33E8AB4585E4033` — Native ID `0xB33E8AB4585E4033` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB33E8AB4585E4033`
/// - C++ signature: `int _0xB33E8AB4585E4033(int p0, int p1, int p2)`
#[doc(alias = "_0xB33E8AB4585E4033")]
#[doc(alias = "N_0xB33E8AB4585E4033")]
#[inline]
pub fn _0xb33e8ab4585e4033(p0: i32, p1: i32, p2: i32) -> i32 {
    invoke(0xB33E8AB4585E4033, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_0xB7D41A12927A624F` — Native ID `0xB7D41A12927A624F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB7D41A12927A624F`
/// - C++ signature: `void _0xB7D41A12927A624F(Any p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0xB7D41A12927A624F")]
#[doc(alias = "N_0xB7D41A12927A624F")]
#[inline]
pub fn _0xb7d41a12927a624f(p0: Any, p1: bool, p2: bool) {
    invoke(0xB7D41A12927A624F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_0xBAF8F65A463DFB9E` — Native ID `0xBAF8F65A463DFB9E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBAF8F65A463DFB9E`
/// - C++ signature: `void _0xBAF8F65A463DFB9E(int p0, Entity p1, int p2)`
#[doc(alias = "_0xBAF8F65A463DFB9E")]
#[doc(alias = "N_0xBAF8F65A463DFB9E")]
#[inline]
pub fn _0xbaf8f65a463dfb9e(p0: i32, p1: Entity, p2: i32) {
    invoke(0xBAF8F65A463DFB9E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_0xBCEC04005EA61048` — Native ID `0xBCEC04005EA61048` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBCEC04005EA61048`
/// - C++ signature: `BOOL _0xBCEC04005EA61048(int p0)`
#[doc(alias = "_0xBCEC04005EA61048")]
#[doc(alias = "N_0xBCEC04005EA61048")]
#[inline]
pub fn _0xbcec04005ea61048(p0: i32) -> bool {
    invoke(0xBCEC04005EA61048, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xC47DF8E8CE79AF1C` — Native ID `0xC47DF8E8CE79AF1C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC47DF8E8CE79AF1C`
/// - C++ signature: `int _0xC47DF8E8CE79AF1C(int p0)`
#[doc(alias = "_0xC47DF8E8CE79AF1C")]
#[doc(alias = "N_0xC47DF8E8CE79AF1C")]
#[inline]
pub fn _0xc47df8e8ce79af1c(p0: i32) -> i32 {
    invoke(0xC47DF8E8CE79AF1C, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xC4E16243430F7907` — Native ID `0xC4E16243430F7907` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC4E16243430F7907`
/// - C++ signature: `void _0xC4E16243430F7907(Entity p0, BOOL p1, int p2, BOOL p3)`
#[doc(alias = "_0xC4E16243430F7907")]
#[doc(alias = "N_0xC4E16243430F7907")]
#[inline]
pub fn _0xc4e16243430f7907(p0: Entity, p1: bool, p2: i32, p3: bool) {
    invoke(0xC4E16243430F7907, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `CAM::_0xC632EEABCBB403C9` — Native ID `0xC632EEABCBB403C9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC632EEABCBB403C9`
/// - C++ signature: `int _0xC632EEABCBB403C9()`
#[doc(alias = "_0xC632EEABCBB403C9")]
#[doc(alias = "N_0xC632EEABCBB403C9")]
#[inline]
pub fn _0xc632eeabcbb403c9() -> i32 {
    invoke(0xC632EEABCBB403C9, |_| {})
}

/// `CAM::_0xCC07BD2C9EB2F4BA` — Native ID `0xCC07BD2C9EB2F4BA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCC07BD2C9EB2F4BA`
/// - C++ signature: `void _0xCC07BD2C9EB2F4BA(Any p0)`
#[doc(alias = "_0xCC07BD2C9EB2F4BA")]
#[doc(alias = "N_0xCC07BD2C9EB2F4BA")]
#[inline]
pub fn _0xcc07bd2c9eb2f4ba(p0: Any) {
    invoke(0xCC07BD2C9EB2F4BA, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xCE5A199ACE0F5739` — Native ID `0xCE5A199ACE0F5739` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCE5A199ACE0F5739`
/// - C++ signature: `Entity _0xCE5A199ACE0F5739(Any p0)`
#[doc(alias = "_0xCE5A199ACE0F5739")]
#[doc(alias = "N_0xCE5A199ACE0F5739")]
#[inline]
pub fn _0xce5a199ace0f5739(p0: Any) -> Entity {
    invoke(0xCE5A199ACE0F5739, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xCF39A624A3C86232` — Native ID `0xCF39A624A3C86232` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCF39A624A3C86232`
/// - C++ signature: `Any _0xCF39A624A3C86232(int p0, Any p1)`
#[doc(alias = "_0xCF39A624A3C86232")]
#[doc(alias = "N_0xCF39A624A3C86232")]
#[inline]
pub fn _0xcf39a624a3c86232(p0: i32, p1: Any) -> Any {
    invoke(0xCF39A624A3C86232, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_0xD20E6BAF34F4CF18` — Native ID `0xD20E6BAF34F4CF18` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD20E6BAF34F4CF18`
/// - C++ signature: `void _0xD20E6BAF34F4CF18()`
#[doc(alias = "_0xD20E6BAF34F4CF18")]
#[doc(alias = "N_0xD20E6BAF34F4CF18")]
#[inline]
pub fn _0xd20e6baf34f4cf18() {
    invoke(0xD20E6BAF34F4CF18, |_| {})
}

/// `CAM::_0xD6B5E3B63D7A02DE` — Native ID `0xD6B5E3B63D7A02DE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD6B5E3B63D7A02DE`
/// - C++ signature: `BOOL _0xD6B5E3B63D7A02DE(int p0)`
#[doc(alias = "_0xD6B5E3B63D7A02DE")]
#[doc(alias = "N_0xD6B5E3B63D7A02DE")]
#[inline]
pub fn _0xd6b5e3b63d7a02de(p0: i32) -> bool {
    invoke(0xD6B5E3B63D7A02DE, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xDC063390A9407E47` — Native ID `0xDC063390A9407E47` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDC063390A9407E47`
/// - C++ signature: `BOOL _0xDC063390A9407E47()`
#[doc(alias = "_0xDC063390A9407E47")]
#[doc(alias = "N_0xDC063390A9407E47")]
#[inline]
pub fn _0xdc063390a9407e47() -> bool {
    invoke(0xDC063390A9407E47, |_| {})
}

/// `CAM::_0xDD4AA653EA2F8271` — Native ID `0xDD4AA653EA2F8271` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDD4AA653EA2F8271`
/// - C++ signature: `BOOL _0xDD4AA653EA2F8271(Any p0)`
#[doc(alias = "_0xDD4AA653EA2F8271")]
#[doc(alias = "N_0xDD4AA653EA2F8271")]
#[inline]
pub fn _0xdd4aa653ea2f8271(p0: Any) -> bool {
    invoke(0xDD4AA653EA2F8271, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xDFF0F2C237224174` — Native ID `0xDFF0F2C237224174` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDFF0F2C237224174`
/// - C++ signature: `void _0xDFF0F2C237224174(Entity p0)`
#[doc(alias = "_0xDFF0F2C237224174")]
#[doc(alias = "N_0xDFF0F2C237224174")]
#[inline]
pub fn _0xdff0f2c237224174(p0: Entity) {
    invoke(0xDFF0F2C237224174, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xE6730FDAA0BDEE03` — Native ID `0xE6730FDAA0BDEE03` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE6730FDAA0BDEE03`
/// - C++ signature: `Entity _0xE6730FDAA0BDEE03(int p0)`
#[doc(alias = "_0xE6730FDAA0BDEE03")]
#[doc(alias = "N_0xE6730FDAA0BDEE03")]
#[inline]
pub fn _0xe6730fdaa0bdee03(p0: i32) -> Entity {
    invoke(0xE6730FDAA0BDEE03, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xE785627253B5B4E5` — Native ID `0xE785627253B5B4E5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE785627253B5B4E5`
/// - C++ signature: `void _0xE785627253B5B4E5(BOOL p0)`
#[doc(alias = "_0xE785627253B5B4E5")]
#[doc(alias = "N_0xE785627253B5B4E5")]
#[inline]
pub fn _0xe785627253b5b4e5(p0: bool) {
    invoke(0xE785627253B5B4E5, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xEE35B42DB169C5D0` — Native ID `0xEE35B42DB169C5D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE35B42DB169C5D0`
/// - C++ signature: `void _0xEE35B42DB169C5D0(BOOL p0, float p1, int p2, int p3, int p4)`
#[doc(alias = "_0xEE35B42DB169C5D0")]
#[doc(alias = "N_0xEE35B42DB169C5D0")]
#[inline]
pub fn _0xee35b42db169c5d0(p0: bool, p1: f32, p2: i32, p3: i32, p4: i32) {
    invoke(0xEE35B42DB169C5D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `CAM::_0xF3D1E646C85D1103` — Native ID `0xF3D1E646C85D1103` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF3D1E646C85D1103`
/// - C++ signature: `Hash _0xF3D1E646C85D1103(int p0)`
#[doc(alias = "_0xF3D1E646C85D1103")]
#[doc(alias = "N_0xF3D1E646C85D1103")]
#[inline]
pub fn _0xf3d1e646c85d1103(p0: i32) -> Hash {
    invoke(0xF3D1E646C85D1103, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xF9D89F596FC8A650` — Native ID `0xF9D89F596FC8A650` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF9D89F596FC8A650`
/// - C++ signature: `void _0xF9D89F596FC8A650(int p0, int p1, int p2, int p3, int p4, BOOL p5, int p6, int p7)`
#[doc(alias = "_0xF9D89F596FC8A650")]
#[doc(alias = "N_0xF9D89F596FC8A650")]
#[inline]
pub fn _0xf9d89f596fc8a650(p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: bool, p6: i32, p7: i32) {
    invoke(0xF9D89F596FC8A650, |args| {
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

/// `CAM::_0xFB6559CAAF4BB56B` — Native ID `0xFB6559CAAF4BB56B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFB6559CAAF4BB56B`
/// - C++ signature: `BOOL _0xFB6559CAAF4BB56B(Any p0)`
#[doc(alias = "_0xFB6559CAAF4BB56B")]
#[doc(alias = "N_0xFB6559CAAF4BB56B")]
#[inline]
pub fn _0xfb6559caaf4bb56b(p0: Any) -> bool {
    invoke(0xFB6559CAAF4BB56B, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_0xFE4F0AC3A113154B` — Native ID `0xFE4F0AC3A113154B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFE4F0AC3A113154B`
/// - C++ signature: `BOOL _0xFE4F0AC3A113154B(Any p0)`
#[doc(alias = "_0xFE4F0AC3A113154B")]
#[doc(alias = "N_0xFE4F0AC3A113154B")]
#[inline]
pub fn _0xfe4f0ac3a113154b(p0: Any) -> bool {
    invoke(0xFE4F0AC3A113154B, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_IS_CAM_DATA_DICT_LOADED` — Native ID `0x1A708DE222F483A5` (`guide`).
///
/// - FiveM Lua alias: `_IsCamDataDictLoaded`
/// - C++ signature: `BOOL _IS_CAM_DATA_DICT_LOADED(int p0)`
#[doc(alias = "_IS_CAM_DATA_DICT_LOADED")]
#[doc(alias = "_IsCamDataDictLoaded")]
#[inline]
pub fn _is_cam_data_dict_loaded(p0: i32) -> bool {
    invoke(0x1A708DE222F483A5, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_LOAD_CAMERA_DATA_DICT` — Native ID `0x389BC6BE95B2DDB0` (`guide`).
///
/// - FiveM Lua alias: `_LoadCameraDataDict`
/// - C++ signature: `void _LOAD_CAMERA_DATA_DICT(int p0)`
#[doc(alias = "_LOAD_CAMERA_DATA_DICT")]
#[doc(alias = "_LoadCameraDataDict")]
#[inline]
pub fn _load_camera_data_dict(p0: i32) {
    invoke(0x389BC6BE95B2DDB0, |args| {
        push_arg(args, &p0);
    })
}

/// `CAM::_REACTIVATE_PED_HEADSHOT_EXECUTE_SLOWCAM` — Native ID `0x11C1E06D679085AE` (`guide`).
///
/// - FiveM Lua alias: `_ReactivatePedHeadshotExecuteSlowcam`
/// - C++ signature: `void _REACTIVATE_PED_HEADSHOT_EXECUTE_SLOWCAM(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_REACTIVATE_PED_HEADSHOT_EXECUTE_SLOWCAM")]
#[doc(alias = "_ReactivatePedHeadshotExecuteSlowcam")]
#[inline]
pub fn _reactivate_ped_headshot_execute_slowcam(p0: Entity, p1: bool, p2: bool) {
    invoke(0x11C1E06D679085AE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `CAM::_SET_CAM_DOF_PARAMS` — Native ID `0x0B0E404D1B486BA1` (`guide`).
///
/// - FiveM Lua alias: `_SetCamDofParams`
/// - C++ signature: `void _SET_CAM_DOF_PARAMS(int p0, Any p1)`
#[doc(alias = "_SET_CAM_DOF_PARAMS")]
#[doc(alias = "_SetCamDofParams")]
#[inline]
pub fn _set_cam_dof_params(p0: i32, p1: Any) {
    invoke(0x0B0E404D1B486BA1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_SET_CAM_FOCUS_DISTANCE` — Native ID `0xE48A98CDEE0CD449` (`guide`).
///
/// - FiveM Lua alias: `_SetCamFocusDistance`
/// - C++ signature: `void _SET_CAM_FOCUS_DISTANCE(int p0, float p1)`
#[doc(alias = "_SET_CAM_FOCUS_DISTANCE")]
#[doc(alias = "_SetCamFocusDistance")]
#[inline]
pub fn _set_cam_focus_distance(p0: i32, p1: f32) {
    invoke(0xE48A98CDEE0CD449, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `CAM::_UNLOAD_CAMERA_DATA_DICT` — Native ID `0x6C6C9CD486741BC3` (`guide`).
///
/// - FiveM Lua alias: `_UnloadCameraDataDict`
/// - C++ signature: `void _UNLOAD_CAMERA_DATA_DICT(int p0)`
#[doc(alias = "_UNLOAD_CAMERA_DATA_DICT")]
#[doc(alias = "_UnloadCameraDataDict")]
#[inline]
pub fn _unload_camera_data_dict(p0: i32) {
    invoke(0x6C6C9CD486741BC3, |args| {
        push_arg(args, &p0);
    })
}
