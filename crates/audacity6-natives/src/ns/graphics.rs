//! GTA VI `GRAPHICS` native functions (157 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `GRAPHICS::ADD_PETROL_TRAIL_DECAL_INFO` — Native ID `0x2FC2D1758CCAB049` (`corroborated`).
///
/// - FiveM Lua alias: `AddPetrolTrailDecalInfo`
/// - C++ signature: `void ADD_PETROL_TRAIL_DECAL_INFO(Vector3 p0, float p1)`
#[doc(alias = "ADD_PETROL_TRAIL_DECAL_INFO")]
#[doc(alias = "AddPetrolTrailDecalInfo")]
#[inline]
pub fn add_petrol_trail_decal_info(p0: Vector3, p1: f32) {
    invoke(0x2FC2D1758CCAB049, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::ADD_VEG_MODIFIER_SPHERE` — Native ID `0xA88BA18B05AF086D` (`corroborated`).
///
/// - FiveM Lua alias: `AddVegModifierSphere`
/// - C++ signature: `int ADD_VEG_MODIFIER_SPHERE(Vector3 p0, float p1, int p2, int p3, Entity p4)`
#[doc(alias = "ADD_VEG_MODIFIER_SPHERE")]
#[doc(alias = "AddVegModifierSphere")]
#[inline]
pub fn add_veg_modifier_sphere(p0: Vector3, p1: f32, p2: i32, p3: i32, p4: Entity) -> i32 {
    invoke(0xA88BA18B05AF086D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `GRAPHICS::ANIMPOSTFX_IS_PRELOADING_BY_STACKHASH` — Native ID `0x64792738A6157FF8` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `AnimpostfxIsPreloadingByStackhash`
/// - C++ signature: `BOOL ANIMPOSTFX_IS_PRELOADING_BY_STACKHASH(Hash p0)`
#[doc(alias = "ANIMPOSTFX_IS_PRELOADING_BY_STACKHASH")]
#[doc(alias = "AnimpostfxIsPreloadingByStackhash")]
#[inline]
pub fn animpostfx_is_preloading_by_stackhash(p0: Hash) -> bool {
    invoke(0x64792738A6157FF8, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::ANIMPOSTFX_STOP_ALL` — Native ID `0xB39B02DE99A9F5F2` (`corroborated`).
///
/// - FiveM Lua alias: `AnimpostfxStopAll`
/// - C++ signature: `void ANIMPOSTFX_STOP_ALL()`
#[doc(alias = "ANIMPOSTFX_STOP_ALL")]
#[doc(alias = "AnimpostfxStopAll")]
#[inline]
pub fn animpostfx_stop_all() {
    invoke(0xB39B02DE99A9F5F2, |_| {})
}

/// `GRAPHICS::BEGIN_CREATE_MISSION_CREATOR_PHOTO_PREVIEW` — Native ID `0x9A94E2D4E005DF1F` (`inferred-medium`).
///
/// - FiveM Lua alias: `BeginCreateMissionCreatorPhotoPreview`
/// - C++ signature: `BOOL BEGIN_CREATE_MISSION_CREATOR_PHOTO_PREVIEW()`
#[doc(alias = "BEGIN_CREATE_MISSION_CREATOR_PHOTO_PREVIEW")]
#[doc(alias = "BeginCreateMissionCreatorPhotoPreview")]
#[inline]
pub fn begin_create_mission_creator_photo_preview() -> bool {
    invoke(0x9A94E2D4E005DF1F, |_| {})
}

/// `GRAPHICS::BEGIN_TAKE_HIGH_QUALITY_PHOTO` — Native ID `0x5FE4CB1E5EA4003F` (`corroborated`).
///
/// - FiveM Lua alias: `BeginTakeHighQualityPhoto`
/// - C++ signature: `BOOL BEGIN_TAKE_HIGH_QUALITY_PHOTO()`
#[doc(alias = "BEGIN_TAKE_HIGH_QUALITY_PHOTO")]
#[doc(alias = "BeginTakeHighQualityPhoto")]
#[inline]
pub fn begin_take_high_quality_photo() -> bool {
    invoke(0x5FE4CB1E5EA4003F, |_| {})
}

/// `GRAPHICS::CLEAR_TIMECYCLE_MODIFIER` — Native ID `0x29CB6E04F1C0B50D` (`corroborated`).
///
/// - FiveM Lua alias: `ClearTimecycleModifier`
/// - C++ signature: `void CLEAR_TIMECYCLE_MODIFIER()`
#[doc(alias = "CLEAR_TIMECYCLE_MODIFIER")]
#[doc(alias = "ClearTimecycleModifier")]
#[inline]
pub fn clear_timecycle_modifier() {
    invoke(0x29CB6E04F1C0B50D, |_| {})
}

/// `GRAPHICS::CREATE_TRACKED_POINT` — Native ID `0xA839634604BFA34C` (`corroborated`).
///
/// - FiveM Lua alias: `CreateTrackedPoint`
/// - C++ signature: `Hash CREATE_TRACKED_POINT()`
#[doc(alias = "CREATE_TRACKED_POINT")]
#[doc(alias = "CreateTrackedPoint")]
#[inline]
pub fn create_tracked_point() -> Hash {
    invoke(0xA839634604BFA34C, |_| {})
}

/// `GRAPHICS::DESTROY_TRACKED_POINT` — Native ID `0xEF6070E3C85A66DD` (`corroborated`).
///
/// - FiveM Lua alias: `DestroyTrackedPoint`
/// - C++ signature: `void DESTROY_TRACKED_POINT(int p0)`
#[doc(alias = "DESTROY_TRACKED_POINT")]
#[doc(alias = "DestroyTrackedPoint")]
#[inline]
pub fn destroy_tracked_point(p0: i32) {
    invoke(0xEF6070E3C85A66DD, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::DISABLE_ENTITYMASK` — Native ID `0x5C23C2F2A366875D` (`corroborated`).
///
/// - FiveM Lua alias: `DisableEntitymask`
/// - C++ signature: `void DISABLE_ENTITYMASK()`
#[doc(alias = "DISABLE_ENTITYMASK")]
#[doc(alias = "DisableEntitymask")]
#[inline]
pub fn disable_entitymask() {
    invoke(0x5C23C2F2A366875D, |_| {})
}

/// `GRAPHICS::DOES_LATEST_BRIEF_STRING_EXIST` — Native ID `0x9A14672A29C1B934` (`inferred-medium`).
///
/// - FiveM Lua alias: `DoesLatestBriefStringExist`
/// - C++ signature: `BOOL DOES_LATEST_BRIEF_STRING_EXIST(int p0)`
#[doc(alias = "DOES_LATEST_BRIEF_STRING_EXIST")]
#[doc(alias = "DoesLatestBriefStringExist")]
#[inline]
pub fn does_latest_brief_string_exist(p0: i32) -> bool {
    invoke(0x9A14672A29C1B934, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::DOES_PARTICLE_FX_LOOPED_EXIST` — Native ID `0x9E1770D5622A500A` (`corroborated`).
///
/// - FiveM Lua alias: `DoesParticleFxLoopedExist`
/// - C++ signature: `BOOL DOES_PARTICLE_FX_LOOPED_EXIST(int p0)`
#[doc(alias = "DOES_PARTICLE_FX_LOOPED_EXIST")]
#[doc(alias = "DoesParticleFxLoopedExist")]
#[inline]
pub fn does_particle_fx_looped_exist(p0: i32) -> bool {
    invoke(0x9E1770D5622A500A, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::DRAW_BINK_MOVIE` — Native ID `0xC55C0C33D58CEC75` (`inferred-high`).
///
/// - FiveM Lua alias: `DrawBinkMovie`
/// - C++ signature: `void DRAW_BINK_MOVIE(int p0, float p1, float p2, float p3, float p4, float p5, int p6, int p7, int p8, int p9)`
#[doc(alias = "DRAW_BINK_MOVIE")]
#[doc(alias = "DrawBinkMovie")]
#[inline]
pub fn draw_bink_movie(p0: i32, p1: f32, p2: f32, p3: f32, p4: f32, p5: f32, p6: i32, p7: i32, p8: i32, p9: i32) {
    invoke(0xC55C0C33D58CEC75, |args| {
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

/// `GRAPHICS::DRAW_LIGHT_WITH_RANGE` — Native ID `0xF206D80B2D261FB3` (`corroborated`).
///
/// - FiveM Lua alias: `DrawLightWithRange`
/// - C++ signature: `void DRAW_LIGHT_WITH_RANGE(Vector3 p0, int p1, int p2, int p3, float p4, float p5)`
#[doc(alias = "DRAW_LIGHT_WITH_RANGE")]
#[doc(alias = "DrawLightWithRange")]
#[inline]
pub fn draw_light_with_range(p0: Vector3, p1: i32, p2: i32, p3: i32, p4: f32, p5: f32) {
    invoke(0xF206D80B2D261FB3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `GRAPHICS::ENABLE_ENTITYMASK` — Native ID `0x85AB03EB0552DC21` (`corroborated`).
///
/// - FiveM Lua alias: `EnableEntitymask`
/// - C++ signature: `void ENABLE_ENTITYMASK()`
#[doc(alias = "ENABLE_ENTITYMASK")]
#[doc(alias = "EnableEntitymask")]
#[inline]
pub fn enable_entitymask() {
    invoke(0x85AB03EB0552DC21, |_| {})
}

/// `GRAPHICS::ENABLE_MOVIE_SUBTITLES` — Native ID `0xCBF612621AD6D7E4` (`inferred-medium`).
///
/// - FiveM Lua alias: `EnableMovieSubtitles`
/// - C++ signature: `void ENABLE_MOVIE_SUBTITLES(BOOL p0)`
#[doc(alias = "ENABLE_MOVIE_SUBTITLES")]
#[doc(alias = "EnableMovieSubtitles")]
#[inline]
pub fn enable_movie_subtitles(p0: bool) {
    invoke(0xCBF612621AD6D7E4, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::ENABLE_PROCOBJ_CREATION` — Native ID `0xE7A3904D7ED3EA9C` (`inferred-medium`).
///
/// - FiveM Lua alias: `EnableProcobjCreation`
/// - C++ signature: `void ENABLE_PROCOBJ_CREATION()`
#[doc(alias = "ENABLE_PROCOBJ_CREATION")]
#[doc(alias = "EnableProcobjCreation")]
#[inline]
pub fn enable_procobj_creation() {
    invoke(0xE7A3904D7ED3EA9C, |_| {})
}

/// `GRAPHICS::END_PETROL_TRAIL_DECALS` — Native ID `0x6CC0C4A9F1ED9551` (`corroborated`).
///
/// - FiveM Lua alias: `EndPetrolTrailDecals`
/// - C++ signature: `void END_PETROL_TRAIL_DECALS()`
#[doc(alias = "END_PETROL_TRAIL_DECALS")]
#[doc(alias = "EndPetrolTrailDecals")]
#[inline]
pub fn end_petrol_trail_decals() {
    invoke(0x6CC0C4A9F1ED9551, |_| {})
}

/// `GRAPHICS::FORCE_EXPOSURE_READBACK` — Native ID `0x03A0BBFA38903B3D` (`inferred-medium`).
///
/// - FiveM Lua alias: `ForceExposureReadback`
/// - C++ signature: `void FORCE_EXPOSURE_READBACK(int p0)`
#[doc(alias = "FORCE_EXPOSURE_READBACK")]
#[doc(alias = "ForceExposureReadback")]
#[inline]
pub fn force_exposure_readback(p0: i32) {
    invoke(0x03A0BBFA38903B3D, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::FREE_MEMORY_FOR_HIGH_QUALITY_PHOTO` — Native ID `0xC690FFD52BAAB827` (`corroborated`).
///
/// - FiveM Lua alias: `FreeMemoryForHighQualityPhoto`
/// - C++ signature: `void FREE_MEMORY_FOR_HIGH_QUALITY_PHOTO()`
#[doc(alias = "FREE_MEMORY_FOR_HIGH_QUALITY_PHOTO")]
#[doc(alias = "FreeMemoryForHighQualityPhoto")]
#[inline]
pub fn free_memory_for_high_quality_photo() {
    invoke(0xC690FFD52BAAB827, |_| {})
}

/// `GRAPHICS::GET_ACTUAL_SCREEN_RESOLUTION` — Native ID `0xB7AE79EB148BBA50` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetActualScreenResolution`
/// - C++ signature: `void GET_ACTUAL_SCREEN_RESOLUTION(Any p0, Any p1)`
#[doc(alias = "GET_ACTUAL_SCREEN_RESOLUTION")]
#[doc(alias = "GetActualScreenResolution")]
#[inline]
pub fn get_actual_screen_resolution(p0: Any, p1: Any) {
    invoke(0xB7AE79EB148BBA50, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::GET_SCREEN_COORD_FROM_WORLD_COORD` — Native ID `0x3374F13934AF2850` (`corroborated`).
///
/// - FiveM Lua alias: `GetScreenCoordFromWorldCoord`
/// - C++ signature: `BOOL GET_SCREEN_COORD_FROM_WORLD_COORD(Vector3 p0, Any p1, Any p2)`
#[doc(alias = "GET_SCREEN_COORD_FROM_WORLD_COORD")]
#[doc(alias = "GetScreenCoordFromWorldCoord")]
#[inline]
pub fn get_screen_coord_from_world_coord(p0: Vector3, p1: Any, p2: Any) -> bool {
    invoke(0x3374F13934AF2850, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::GET_STATUS_OF_SAVE_HIGH_QUALITY_PHOTO` — Native ID `0x8BF6DC7C2999C13C` (`corroborated`).
///
/// - FiveM Lua alias: `GetStatusOfSaveHighQualityPhoto`
/// - C++ signature: `int GET_STATUS_OF_SAVE_HIGH_QUALITY_PHOTO()`
#[doc(alias = "GET_STATUS_OF_SAVE_HIGH_QUALITY_PHOTO")]
#[doc(alias = "GetStatusOfSaveHighQualityPhoto")]
#[inline]
pub fn get_status_of_save_high_quality_photo() -> i32 {
    invoke(0x8BF6DC7C2999C13C, |_| {})
}

/// `GRAPHICS::GET_STATUS_OF_SORTED_LIST_OPERATION` — Native ID `0x8BF742F34D776B32` (`corroborated`).
///
/// - FiveM Lua alias: `GetStatusOfSortedListOperation`
/// - C++ signature: `int GET_STATUS_OF_SORTED_LIST_OPERATION()`
#[doc(alias = "GET_STATUS_OF_SORTED_LIST_OPERATION")]
#[doc(alias = "GetStatusOfSortedListOperation")]
#[inline]
pub fn get_status_of_sorted_list_operation() -> i32 {
    invoke(0x8BF742F34D776B32, |_| {})
}

/// `GRAPHICS::GET_STATUS_OF_TAKE_HIGH_QUALITY_PHOTO` — Native ID `0xC334E8DAB5C258B3` (`corroborated`).
///
/// - FiveM Lua alias: `GetStatusOfTakeHighQualityPhoto`
/// - C++ signature: `int GET_STATUS_OF_TAKE_HIGH_QUALITY_PHOTO()`
#[doc(alias = "GET_STATUS_OF_TAKE_HIGH_QUALITY_PHOTO")]
#[doc(alias = "GetStatusOfTakeHighQualityPhoto")]
#[inline]
pub fn get_status_of_take_high_quality_photo() -> i32 {
    invoke(0xC334E8DAB5C258B3, |_| {})
}

/// `GRAPHICS::GET_TIMECYCLE_MODIFIER_INDEX` — Native ID `0x6C1D4C2C58FAC6BD` (`corroborated`).
///
/// - FiveM Lua alias: `GetTimecycleModifierIndex`
/// - C++ signature: `int GET_TIMECYCLE_MODIFIER_INDEX()`
#[doc(alias = "GET_TIMECYCLE_MODIFIER_INDEX")]
#[doc(alias = "GetTimecycleModifierIndex")]
#[inline]
pub fn get_timecycle_modifier_index() -> i32 {
    invoke(0x6C1D4C2C58FAC6BD, |_| {})
}

/// `GRAPHICS::GET_TV_VOLUME` — Native ID `0xCEA3CA9CBC0E6009` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetTvVolume`
/// - C++ signature: `float GET_TV_VOLUME()`
#[doc(alias = "GET_TV_VOLUME")]
#[doc(alias = "GetTvVolume")]
#[inline]
pub fn get_tv_volume() -> f32 {
    invoke(0xCEA3CA9CBC0E6009, |_| {})
}

/// `GRAPHICS::GET_USINGNIGHTVISION` — Native ID `0x52ABE06D336CE110` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetUsingnightvision`
/// - C++ signature: `BOOL GET_USINGNIGHTVISION()`
#[doc(alias = "GET_USINGNIGHTVISION")]
#[doc(alias = "GetUsingnightvision")]
#[inline]
pub fn get_usingnightvision() -> bool {
    invoke(0x52ABE06D336CE110, |_| {})
}

/// `GRAPHICS::GET_USINGSEETHROUGH` — Native ID `0x0B15CA92A2856813` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetUsingseethrough`
/// - C++ signature: `BOOL GET_USINGSEETHROUGH()`
#[doc(alias = "GET_USINGSEETHROUGH")]
#[doc(alias = "GetUsingseethrough")]
#[inline]
pub fn get_usingseethrough() -> bool {
    invoke(0x0B15CA92A2856813, |_| {})
}

/// `GRAPHICS::IS_TRACKED_POINT_VISIBLE` — Native ID `0xEA604B72344FA945` (`corroborated`).
///
/// - FiveM Lua alias: `IsTrackedPointVisible`
/// - C++ signature: `BOOL IS_TRACKED_POINT_VISIBLE(int p0)`
#[doc(alias = "IS_TRACKED_POINT_VISIBLE")]
#[doc(alias = "IsTrackedPointVisible")]
#[inline]
pub fn is_tracked_point_visible(p0: i32) -> bool {
    invoke(0xEA604B72344FA945, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::QUEUE_OPERATION_TO_CREATE_SORTED_LIST_OF_PHOTOS` — Native ID `0x778CB5815BD120E1` (`corroborated`).
///
/// - FiveM Lua alias: `QueueOperationToCreateSortedListOfPhotos`
/// - C++ signature: `BOOL QUEUE_OPERATION_TO_CREATE_SORTED_LIST_OF_PHOTOS()`
#[doc(alias = "QUEUE_OPERATION_TO_CREATE_SORTED_LIST_OF_PHOTOS")]
#[doc(alias = "QueueOperationToCreateSortedListOfPhotos")]
#[inline]
pub fn queue_operation_to_create_sorted_list_of_photos() -> bool {
    invoke(0x778CB5815BD120E1, |_| {})
}

/// `GRAPHICS::REMOVE_DECAL` — Native ID `0xD14F4477B658DFAA` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveDecal`
/// - C++ signature: `void REMOVE_DECAL(int p0)`
#[doc(alias = "REMOVE_DECAL")]
#[doc(alias = "RemoveDecal")]
#[inline]
pub fn remove_decal(p0: i32) {
    invoke(0xD14F4477B658DFAA, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::REMOVE_DECALS_FROM_OBJECT` — Native ID `0x1FFECEBF04768D45` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveDecalsFromObject`
/// - C++ signature: `void REMOVE_DECALS_FROM_OBJECT(Entity p0)`
#[doc(alias = "REMOVE_DECALS_FROM_OBJECT")]
#[doc(alias = "RemoveDecalsFromObject")]
#[inline]
pub fn remove_decals_from_object(p0: Entity) {
    invoke(0x1FFECEBF04768D45, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::REMOVE_DECALS_FROM_VEHICLE` — Native ID `0x28D1EA2EEAD34512` (`inferred-medium`).
///
/// - FiveM Lua alias: `RemoveDecalsFromVehicle`
/// - C++ signature: `void REMOVE_DECALS_FROM_VEHICLE(Entity p0)`
#[doc(alias = "REMOVE_DECALS_FROM_VEHICLE")]
#[doc(alias = "RemoveDecalsFromVehicle")]
#[inline]
pub fn remove_decals_from_vehicle(p0: Entity) {
    invoke(0x28D1EA2EEAD34512, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::REMOVE_DECALS_IN_RANGE` — Native ID `0xFD6FD4BF7921A605` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveDecalsInRange`
/// - C++ signature: `void REMOVE_DECALS_IN_RANGE(Vector3 p0, float p1)`
#[doc(alias = "REMOVE_DECALS_IN_RANGE")]
#[doc(alias = "RemoveDecalsInRange")]
#[inline]
pub fn remove_decals_in_range(p0: Vector3, p1: f32) {
    invoke(0xFD6FD4BF7921A605, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::REMOVE_PARTICLE_FX` — Native ID `0x863676D6BA6A670A` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveParticleFx`
/// - C++ signature: `void REMOVE_PARTICLE_FX(int p0, BOOL p1)`
#[doc(alias = "REMOVE_PARTICLE_FX")]
#[doc(alias = "RemoveParticleFx")]
#[inline]
pub fn remove_particle_fx(p0: i32, p1: bool) {
    invoke(0x863676D6BA6A670A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::REMOVE_PARTICLE_FX_IN_RANGE` — Native ID `0x359DC497784A6FA1` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveParticleFxInRange`
/// - C++ signature: `void REMOVE_PARTICLE_FX_IN_RANGE(Vector3 p0, float p1)`
#[doc(alias = "REMOVE_PARTICLE_FX_IN_RANGE")]
#[doc(alias = "RemoveParticleFxInRange")]
#[inline]
pub fn remove_particle_fx_in_range(p0: Vector3, p1: f32) {
    invoke(0x359DC497784A6FA1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::REMOVE_VEG_MODIFIER_SPHERE` — Native ID `0xFC04985D630E7C93` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveVegModifierSphere`
/// - C++ signature: `void REMOVE_VEG_MODIFIER_SPHERE(int p0, BOOL p1)`
#[doc(alias = "REMOVE_VEG_MODIFIER_SPHERE")]
#[doc(alias = "RemoveVegModifierSphere")]
#[inline]
pub fn remove_veg_modifier_sphere(p0: i32, p1: bool) {
    invoke(0xFC04985D630E7C93, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::REMOVE_VEHICLE_CREW_EMBLEM` — Native ID `0x80843699C4B400F2` (`inferred-medium`).
///
/// - FiveM Lua alias: `RemoveVehicleCrewEmblem`
/// - C++ signature: `void REMOVE_VEHICLE_CREW_EMBLEM(Entity p0, int p1)`
#[doc(alias = "REMOVE_VEHICLE_CREW_EMBLEM")]
#[doc(alias = "RemoveVehicleCrewEmblem")]
#[inline]
pub fn remove_vehicle_crew_emblem(p0: Entity, p1: i32) {
    invoke(0x80843699C4B400F2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::REQUEST_STREAMED_TEXTURE_DICT` — Native ID `0x7564A64B94C1FF5E` (`inferred-medium`).
///
/// - FiveM Lua alias: `RequestStreamedTextureDict`
/// - C++ signature: `void REQUEST_STREAMED_TEXTURE_DICT(Any p0, BOOL p1)`
#[doc(alias = "REQUEST_STREAMED_TEXTURE_DICT")]
#[doc(alias = "RequestStreamedTextureDict")]
#[inline]
pub fn request_streamed_texture_dict(p0: Any, p1: bool) {
    invoke(0x7564A64B94C1FF5E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::RESET_PARTICLE_FX_OVERRIDE` — Native ID `0x0818D210D8B4C254` (`corroborated`).
///
/// - FiveM Lua alias: `ResetParticleFxOverride`
/// - C++ signature: `void RESET_PARTICLE_FX_OVERRIDE(int p0)`
#[doc(alias = "RESET_PARTICLE_FX_OVERRIDE")]
#[doc(alias = "ResetParticleFxOverride")]
#[inline]
pub fn reset_particle_fx_override(p0: i32) {
    invoke(0x0818D210D8B4C254, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::SAVE_HIGH_QUALITY_PHOTO` — Native ID `0x8949756EA89C6027` (`corroborated`).
///
/// - FiveM Lua alias: `SaveHighQualityPhoto`
/// - C++ signature: `BOOL SAVE_HIGH_QUALITY_PHOTO(BOOL p0)`
#[doc(alias = "SAVE_HIGH_QUALITY_PHOTO")]
#[doc(alias = "SaveHighQualityPhoto")]
#[inline]
pub fn save_high_quality_photo(p0: bool) -> bool {
    invoke(0x8949756EA89C6027, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_LOOPED_ALPHA` — Native ID `0xDCB08FAB77879189` (`corroborated`).
///
/// - FiveM Lua alias: `SetParticleFxLoopedAlpha`
/// - C++ signature: `void SET_PARTICLE_FX_LOOPED_ALPHA(int p0, float p1)`
#[doc(alias = "SET_PARTICLE_FX_LOOPED_ALPHA")]
#[doc(alias = "SetParticleFxLoopedAlpha")]
#[inline]
pub fn set_particle_fx_looped_alpha(p0: i32, p1: f32) {
    invoke(0xDCB08FAB77879189, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_LOOPED_COLOUR` — Native ID `0x9E39EF33DC678603` (`corroborated`).
///
/// - FiveM Lua alias: `SetParticleFxLoopedColour`
/// - C++ signature: `void SET_PARTICLE_FX_LOOPED_COLOUR(int p0, float p1, float p2, float p3, BOOL p4)`
#[doc(alias = "SET_PARTICLE_FX_LOOPED_COLOUR")]
#[doc(alias = "SetParticleFxLoopedColour")]
#[inline]
pub fn set_particle_fx_looped_colour(p0: i32, p1: f32, p2: f32, p3: f32, p4: bool) {
    invoke(0x9E39EF33DC678603, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_LOOPED_EVOLUTION` — Native ID `0x4F05327FC98B0C76` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetParticleFxLoopedEvolution`
/// - C++ signature: `void SET_PARTICLE_FX_LOOPED_EVOLUTION(int p0, int p1, float p2, BOOL p3)`
#[doc(alias = "SET_PARTICLE_FX_LOOPED_EVOLUTION")]
#[doc(alias = "SetParticleFxLoopedEvolution")]
#[inline]
pub fn set_particle_fx_looped_evolution(p0: i32, p1: i32, p2: f32, p3: bool) {
    invoke(0x4F05327FC98B0C76, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_LOOPED_FAR_CLIP_DIST` — Native ID `0x25F5285564FB2B8E` (`corroborated`).
///
/// - FiveM Lua alias: `SetParticleFxLoopedFarClipDist`
/// - C++ signature: `void SET_PARTICLE_FX_LOOPED_FAR_CLIP_DIST(int p0, float p1)`
#[doc(alias = "SET_PARTICLE_FX_LOOPED_FAR_CLIP_DIST")]
#[doc(alias = "SetParticleFxLoopedFarClipDist")]
#[inline]
pub fn set_particle_fx_looped_far_clip_dist(p0: i32, p1: f32) {
    invoke(0x25F5285564FB2B8E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_LOOPED_OFFSETS` — Native ID `0x36B017C42C5B56A0` (`corroborated`).
///
/// - FiveM Lua alias: `SetParticleFxLoopedOffsets`
/// - C++ signature: `void SET_PARTICLE_FX_LOOPED_OFFSETS(int p0, Vector3 p1, Vector3 p2)`
#[doc(alias = "SET_PARTICLE_FX_LOOPED_OFFSETS")]
#[doc(alias = "SetParticleFxLoopedOffsets")]
#[inline]
pub fn set_particle_fx_looped_offsets(p0: i32, p1: Vector3, p2: Vector3) {
    invoke(0x36B017C42C5B56A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_LOOPED_SCALE` — Native ID `0x672F6C48E561E3F2` (`corroborated`).
///
/// - FiveM Lua alias: `SetParticleFxLoopedScale`
/// - C++ signature: `void SET_PARTICLE_FX_LOOPED_SCALE(int p0, float p1)`
#[doc(alias = "SET_PARTICLE_FX_LOOPED_SCALE")]
#[doc(alias = "SetParticleFxLoopedScale")]
#[inline]
pub fn set_particle_fx_looped_scale(p0: i32, p1: f32) {
    invoke(0x672F6C48E561E3F2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_NON_LOOPED_ALPHA` — Native ID `0x58FD9315175CA6C7` (`corroborated`).
///
/// - FiveM Lua alias: `SetParticleFxNonLoopedAlpha`
/// - C++ signature: `void SET_PARTICLE_FX_NON_LOOPED_ALPHA(float p0)`
#[doc(alias = "SET_PARTICLE_FX_NON_LOOPED_ALPHA")]
#[doc(alias = "SetParticleFxNonLoopedAlpha")]
#[inline]
pub fn set_particle_fx_non_looped_alpha(p0: f32) {
    invoke(0x58FD9315175CA6C7, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_NON_LOOPED_COLOUR` — Native ID `0x9A885CA49F47A412` (`corroborated`).
///
/// - FiveM Lua alias: `SetParticleFxNonLoopedColour`
/// - C++ signature: `void SET_PARTICLE_FX_NON_LOOPED_COLOUR(float p0, float p1, float p2)`
#[doc(alias = "SET_PARTICLE_FX_NON_LOOPED_COLOUR")]
#[doc(alias = "SetParticleFxNonLoopedColour")]
#[inline]
pub fn set_particle_fx_non_looped_colour(p0: f32, p1: f32, p2: f32) {
    invoke(0x9A885CA49F47A412, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::SET_PARTICLE_FX_OVERRIDE` — Native ID `0x6163816A418EE5E9` (`corroborated`).
///
/// - FiveM Lua alias: `SetParticleFxOverride`
/// - C++ signature: `void SET_PARTICLE_FX_OVERRIDE(int p0, int p1)`
#[doc(alias = "SET_PARTICLE_FX_OVERRIDE")]
#[doc(alias = "SetParticleFxOverride")]
#[inline]
pub fn set_particle_fx_override(p0: i32, p1: i32) {
    invoke(0x6163816A418EE5E9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::SET_SCRIPT_GFX_DRAW_ORDER` — Native ID `0xE374C7EB303387C6` (`corroborated`).
///
/// - FiveM Lua alias: `SetScriptGfxDrawOrder`
/// - C++ signature: `void SET_SCRIPT_GFX_DRAW_ORDER(int p0)`
#[doc(alias = "SET_SCRIPT_GFX_DRAW_ORDER")]
#[doc(alias = "SetScriptGfxDrawOrder")]
#[inline]
pub fn set_script_gfx_draw_order(p0: i32) {
    invoke(0xE374C7EB303387C6, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::SET_SKIDMARK_RANGE_SCALE` — Native ID `0xF0738B2F5AC37282` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetSkidmarkRangeScale`
/// - C++ signature: `void SET_SKIDMARK_RANGE_SCALE(float p0)`
#[doc(alias = "SET_SKIDMARK_RANGE_SCALE")]
#[doc(alias = "SetSkidmarkRangeScale")]
#[inline]
pub fn set_skidmark_range_scale(p0: f32) {
    invoke(0xF0738B2F5AC37282, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::SET_TIMECYCLE_MODIFIER_STRENGTH` — Native ID `0x3AB3C0C80248B363` (`corroborated`).
///
/// - FiveM Lua alias: `SetTimecycleModifierStrength`
/// - C++ signature: `void SET_TIMECYCLE_MODIFIER_STRENGTH(float p0)`
#[doc(alias = "SET_TIMECYCLE_MODIFIER_STRENGTH")]
#[doc(alias = "SetTimecycleModifierStrength")]
#[inline]
pub fn set_timecycle_modifier_strength(p0: f32) {
    invoke(0x3AB3C0C80248B363, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::SET_TRACKED_POINT_INFO` — Native ID `0xBFB2B0D309025C2B` (`corroborated`).
///
/// - FiveM Lua alias: `SetTrackedPointInfo`
/// - C++ signature: `void SET_TRACKED_POINT_INFO(int p0, Vector3 p1, float p2)`
#[doc(alias = "SET_TRACKED_POINT_INFO")]
#[doc(alias = "SetTrackedPointInfo")]
#[inline]
pub fn set_tracked_point_info(p0: i32, p1: Vector3, p2: f32) {
    invoke(0xBFB2B0D309025C2B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::SET_TRANSITION_OUT_OF_TIMECYCLE_MODIFIER` — Native ID `0xDF26AA2B44938F80` (`corroborated`).
///
/// - FiveM Lua alias: `SetTransitionOutOfTimecycleModifier`
/// - C++ signature: `void SET_TRANSITION_OUT_OF_TIMECYCLE_MODIFIER(float p0)`
#[doc(alias = "SET_TRANSITION_OUT_OF_TIMECYCLE_MODIFIER")]
#[doc(alias = "SetTransitionOutOfTimecycleModifier")]
#[inline]
pub fn set_transition_out_of_timecycle_modifier(p0: f32) {
    invoke(0xDF26AA2B44938F80, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::SET_TRANSITION_TIMECYCLE_MODIFIER` — Native ID `0x0B7E27F3006D85F6` (`corroborated`).
///
/// - FiveM Lua alias: `SetTransitionTimecycleModifier`
/// - C++ signature: `void SET_TRANSITION_TIMECYCLE_MODIFIER(int p0, float p1)`
#[doc(alias = "SET_TRANSITION_TIMECYCLE_MODIFIER")]
#[doc(alias = "SetTransitionTimecycleModifier")]
#[inline]
pub fn set_transition_timecycle_modifier(p0: i32, p1: f32) {
    invoke(0x0B7E27F3006D85F6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::START_PETROL_TRAIL_DECALS` — Native ID `0xAFB0FFCEB90DB929` (`corroborated`).
///
/// - FiveM Lua alias: `StartPetrolTrailDecals`
/// - C++ signature: `void START_PETROL_TRAIL_DECALS(int p0, float p1)`
#[doc(alias = "START_PETROL_TRAIL_DECALS")]
#[doc(alias = "StartPetrolTrailDecals")]
#[inline]
pub fn start_petrol_trail_decals(p0: i32, p1: f32) {
    invoke(0xAFB0FFCEB90DB929, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::STOP_PARTICLE_FX_LOOPED` — Native ID `0xF774ECC4DD68F0C5` (`corroborated`).
///
/// - FiveM Lua alias: `StopParticleFxLooped`
/// - C++ signature: `void STOP_PARTICLE_FX_LOOPED(int p0, BOOL p1)`
#[doc(alias = "STOP_PARTICLE_FX_LOOPED")]
#[doc(alias = "StopParticleFxLooped")]
#[inline]
pub fn stop_particle_fx_looped(p0: i32, p1: bool) {
    invoke(0xF774ECC4DD68F0C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::UI3DSCENE_CLEAR_PATCHED_DATA` — Native ID `0x7FD1CCEAE434BF6D` (`inferred-medium`).
///
/// - FiveM Lua alias: `Ui3dsceneClearPatchedData`
/// - C++ signature: `void UI3DSCENE_CLEAR_PATCHED_DATA()`
#[doc(alias = "UI3DSCENE_CLEAR_PATCHED_DATA")]
#[doc(alias = "Ui3dsceneClearPatchedData")]
#[inline]
pub fn ui3dscene_clear_patched_data() {
    invoke(0x7FD1CCEAE434BF6D, |_| {})
}

/// `GRAPHICS::USE_PARTICLE_FX_ASSET` — Native ID `0x3DCB22ED5EF24F80` (`corroborated`).
///
/// - FiveM Lua alias: `UseParticleFxAsset`
/// - C++ signature: `void USE_PARTICLE_FX_ASSET(int p0)`
#[doc(alias = "USE_PARTICLE_FX_ASSET")]
#[doc(alias = "UseParticleFxAsset")]
#[inline]
pub fn use_particle_fx_asset(p0: i32) {
    invoke(0x3DCB22ED5EF24F80, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::WASH_DECALS_FROM_VEHICLE` — Native ID `0x4DBA312A4981EA48` (`inferred-medium`).
///
/// - FiveM Lua alias: `WashDecalsFromVehicle`
/// - C++ signature: `void WASH_DECALS_FROM_VEHICLE(Entity p0, float p1)`
#[doc(alias = "WASH_DECALS_FROM_VEHICLE")]
#[doc(alias = "WashDecalsFromVehicle")]
#[inline]
pub fn wash_decals_from_vehicle(p0: Entity, p1: f32) {
    invoke(0x4DBA312A4981EA48, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::WASH_DECALS_IN_RANGE` — Native ID `0xA46CA2766B1A6B7D` (`inferred-medium`).
///
/// - FiveM Lua alias: `WashDecalsInRange`
/// - C++ signature: `void WASH_DECALS_IN_RANGE(Vector3 p0, float p1, float p2)`
#[doc(alias = "WASH_DECALS_IN_RANGE")]
#[doc(alias = "WashDecalsInRange")]
#[inline]
pub fn wash_decals_in_range(p0: Vector3, p1: f32, p2: f32) {
    invoke(0xA46CA2766B1A6B7D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0x08659E40A09AAA6C` — Native ID `0x08659E40A09AAA6C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x08659E40A09AAA6C`
/// - C++ signature: `int _0x08659E40A09AAA6C(Entity p0, Any p1)`
#[doc(alias = "_0x08659E40A09AAA6C")]
#[doc(alias = "N_0x08659E40A09AAA6C")]
#[inline]
pub fn _0x08659e40a09aaa6c(p0: Entity, p1: Any) -> i32 {
    invoke(0x08659E40A09AAA6C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x0AFE63CD19E102C4` — Native ID `0x0AFE63CD19E102C4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0AFE63CD19E102C4`
/// - C++ signature: `void _0x0AFE63CD19E102C4(Entity p0, BOOL p1)`
#[doc(alias = "_0x0AFE63CD19E102C4")]
#[doc(alias = "N_0x0AFE63CD19E102C4")]
#[inline]
pub fn _0x0afe63cd19e102c4(p0: Entity, p1: bool) {
    invoke(0x0AFE63CD19E102C4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x0D96F281DFAF76C5` — Native ID `0x0D96F281DFAF76C5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0D96F281DFAF76C5`
/// - C++ signature: `void _0x0D96F281DFAF76C5(int p0, BOOL p1, Entity p2)`
#[doc(alias = "_0x0D96F281DFAF76C5")]
#[doc(alias = "N_0x0D96F281DFAF76C5")]
#[inline]
pub fn _0x0d96f281dfaf76c5(p0: i32, p1: bool, p2: Entity) {
    invoke(0x0D96F281DFAF76C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0x1901FB8088931194` — Native ID `0x1901FB8088931194` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1901FB8088931194`
/// - C++ signature: `Any _0x1901FB8088931194(Vector3 p0, Vector3 p1, float p2, float p3, float p4)`
#[doc(alias = "_0x1901FB8088931194")]
#[doc(alias = "N_0x1901FB8088931194")]
#[inline]
pub fn _0x1901fb8088931194(p0: Vector3, p1: Vector3, p2: f32, p3: f32, p4: f32) -> Any {
    invoke(0x1901FB8088931194, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `GRAPHICS::_0x1BBEB270B8C1C77B` — Native ID `0x1BBEB270B8C1C77B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1BBEB270B8C1C77B`
/// - C++ signature: `void _0x1BBEB270B8C1C77B(int p0, int p1)`
#[doc(alias = "_0x1BBEB270B8C1C77B")]
#[doc(alias = "N_0x1BBEB270B8C1C77B")]
#[inline]
pub fn _0x1bbeb270b8c1c77b(p0: i32, p1: i32) {
    invoke(0x1BBEB270B8C1C77B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x1C9988A5E9EC7241` — Native ID `0x1C9988A5E9EC7241` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1C9988A5E9EC7241`
/// - C++ signature: `void _0x1C9988A5E9EC7241(int p0)`
#[doc(alias = "_0x1C9988A5E9EC7241")]
#[doc(alias = "N_0x1C9988A5E9EC7241")]
#[inline]
pub fn _0x1c9988a5e9ec7241(p0: i32) {
    invoke(0x1C9988A5E9EC7241, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0x1D7FBA4C5BE761AA` — Native ID `0x1D7FBA4C5BE761AA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1D7FBA4C5BE761AA`
/// - C++ signature: `void _0x1D7FBA4C5BE761AA(int p0, int p1, BOOL p2)`
#[doc(alias = "_0x1D7FBA4C5BE761AA")]
#[doc(alias = "N_0x1D7FBA4C5BE761AA")]
#[inline]
pub fn _0x1d7fba4c5be761aa(p0: i32, p1: i32, p2: bool) {
    invoke(0x1D7FBA4C5BE761AA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0x2182A6CDBAE7E971` — Native ID `0x2182A6CDBAE7E971` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2182A6CDBAE7E971`
/// - C++ signature: `void _0x2182A6CDBAE7E971(Any p0, BOOL p1)`
#[doc(alias = "_0x2182A6CDBAE7E971")]
#[doc(alias = "N_0x2182A6CDBAE7E971")]
#[inline]
pub fn _0x2182a6cdbae7e971(p0: Any, p1: bool) {
    invoke(0x2182A6CDBAE7E971, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x2193BF6A96393F03` — Native ID `0x2193BF6A96393F03` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2193BF6A96393F03`
/// - C++ signature: `void _0x2193BF6A96393F03(int p0, int p1, int p2)`
#[doc(alias = "_0x2193BF6A96393F03")]
#[doc(alias = "N_0x2193BF6A96393F03")]
#[inline]
pub fn _0x2193bf6a96393f03(p0: i32, p1: i32, p2: i32) {
    invoke(0x2193BF6A96393F03, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0x21A3A4042A77F3DC` — Native ID `0x21A3A4042A77F3DC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x21A3A4042A77F3DC`
/// - C++ signature: `void _0x21A3A4042A77F3DC()`
#[doc(alias = "_0x21A3A4042A77F3DC")]
#[doc(alias = "N_0x21A3A4042A77F3DC")]
#[inline]
pub fn _0x21a3a4042a77f3dc() {
    invoke(0x21A3A4042A77F3DC, |_| {})
}

/// `GRAPHICS::_0x22FB932ECB86D078` — Native ID `0x22FB932ECB86D078` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x22FB932ECB86D078`
/// - C++ signature: `void _0x22FB932ECB86D078(int p0, int p1)`
#[doc(alias = "_0x22FB932ECB86D078")]
#[doc(alias = "N_0x22FB932ECB86D078")]
#[inline]
pub fn _0x22fb932ecb86d078(p0: i32, p1: i32) {
    invoke(0x22FB932ECB86D078, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x2A600D742A318BD9` — Native ID `0x2A600D742A318BD9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2A600D742A318BD9`
/// - C++ signature: `void _0x2A600D742A318BD9(Entity p0, BOOL p1)`
#[doc(alias = "_0x2A600D742A318BD9")]
#[doc(alias = "N_0x2A600D742A318BD9")]
#[inline]
pub fn _0x2a600d742a318bd9(p0: Entity, p1: bool) {
    invoke(0x2A600D742A318BD9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x36F111084DF563F4` — Native ID `0x36F111084DF563F4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x36F111084DF563F4`
/// - C++ signature: `void _0x36F111084DF563F4(int p0, int p1, BOOL p2, int p3)`
#[doc(alias = "_0x36F111084DF563F4")]
#[doc(alias = "N_0x36F111084DF563F4")]
#[inline]
pub fn _0x36f111084df563f4(p0: i32, p1: i32, p2: bool, p3: i32) {
    invoke(0x36F111084DF563F4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `GRAPHICS::_0x3DC7ED18A4717EB2` — Native ID `0x3DC7ED18A4717EB2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3DC7ED18A4717EB2`
/// - C++ signature: `void _0x3DC7ED18A4717EB2(int p0, BOOL p1)`
#[doc(alias = "_0x3DC7ED18A4717EB2")]
#[doc(alias = "N_0x3DC7ED18A4717EB2")]
#[inline]
pub fn _0x3dc7ed18a4717eb2(p0: i32, p1: bool) {
    invoke(0x3DC7ED18A4717EB2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x3E0305B7E716C140` — Native ID `0x3E0305B7E716C140` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3E0305B7E716C140`
/// - C++ signature: `int _0x3E0305B7E716C140(int p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0x3E0305B7E716C140")]
#[doc(alias = "N_0x3E0305B7E716C140")]
#[inline]
pub fn _0x3e0305b7e716c140(p0: i32, p1: bool, p2: bool) -> i32 {
    invoke(0x3E0305B7E716C140, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0x4216A58F72734BD2` — Native ID `0x4216A58F72734BD2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4216A58F72734BD2`
/// - C++ signature: `void _0x4216A58F72734BD2(float p0)`
#[doc(alias = "_0x4216A58F72734BD2")]
#[doc(alias = "N_0x4216A58F72734BD2")]
#[inline]
pub fn _0x4216a58f72734bd2(p0: f32) {
    invoke(0x4216A58F72734BD2, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0x444E2D56C3138C38` — Native ID `0x444E2D56C3138C38` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x444E2D56C3138C38`
/// - C++ signature: `void _0x444E2D56C3138C38(Entity p0, BOOL p1)`
#[doc(alias = "_0x444E2D56C3138C38")]
#[doc(alias = "N_0x444E2D56C3138C38")]
#[inline]
pub fn _0x444e2d56c3138c38(p0: Entity, p1: bool) {
    invoke(0x444E2D56C3138C38, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x453A5B27FB788D81` — Native ID `0x453A5B27FB788D81` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x453A5B27FB788D81`
/// - C++ signature: `void _0x453A5B27FB788D81()`
#[doc(alias = "_0x453A5B27FB788D81")]
#[doc(alias = "N_0x453A5B27FB788D81")]
#[inline]
pub fn _0x453a5b27fb788d81() {
    invoke(0x453A5B27FB788D81, |_| {})
}

/// `GRAPHICS::_0x45A95ACAA3489E76` — Native ID `0x45A95ACAA3489E76` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x45A95ACAA3489E76`
/// - C++ signature: `BOOL _0x45A95ACAA3489E76(int p0, int p1)`
#[doc(alias = "_0x45A95ACAA3489E76")]
#[doc(alias = "N_0x45A95ACAA3489E76")]
#[inline]
pub fn _0x45a95acaa3489e76(p0: i32, p1: i32) -> bool {
    invoke(0x45A95ACAA3489E76, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x4867B623E50FD1C3` — Native ID `0x4867B623E50FD1C3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4867B623E50FD1C3`
/// - C++ signature: `void _0x4867B623E50FD1C3(Vector3 p0, float p1)`
#[doc(alias = "_0x4867B623E50FD1C3")]
#[doc(alias = "N_0x4867B623E50FD1C3")]
#[inline]
pub fn _0x4867b623e50fd1c3(p0: Vector3, p1: f32) {
    invoke(0x4867B623E50FD1C3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x4A6560C618A11572` — Native ID `0x4A6560C618A11572` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4A6560C618A11572`
/// - C++ signature: `void _0x4A6560C618A11572(Entity p0, Vector3 p1, BOOL p2, float p3, BOOL p4)`
#[doc(alias = "_0x4A6560C618A11572")]
#[doc(alias = "N_0x4A6560C618A11572")]
#[inline]
pub fn _0x4a6560c618a11572(p0: Entity, p1: Vector3, p2: bool, p3: f32, p4: bool) {
    invoke(0x4A6560C618A11572, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `GRAPHICS::_0x4B19141A09177B76` — Native ID `0x4B19141A09177B76` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4B19141A09177B76`
/// - C++ signature: `void _0x4B19141A09177B76(Entity p0, BOOL p1)`
#[doc(alias = "_0x4B19141A09177B76")]
#[doc(alias = "N_0x4B19141A09177B76")]
#[inline]
pub fn _0x4b19141a09177b76(p0: Entity, p1: bool) {
    invoke(0x4B19141A09177B76, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x56DA22EEE710CD38` — Native ID `0x56DA22EEE710CD38` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x56DA22EEE710CD38`
/// - C++ signature: `void _0x56DA22EEE710CD38(Vector3 p0, Vector3 p1, float p2, float p3, float p4, float p5)`
#[doc(alias = "_0x56DA22EEE710CD38")]
#[doc(alias = "N_0x56DA22EEE710CD38")]
#[inline]
pub fn _0x56da22eee710cd38(p0: Vector3, p1: Vector3, p2: f32, p3: f32, p4: f32, p5: f32) {
    invoke(0x56DA22EEE710CD38, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `GRAPHICS::_0x57CF6D095691C719` — Native ID `0x57CF6D095691C719` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x57CF6D095691C719`
/// - C++ signature: `BOOL _0x57CF6D095691C719(Any p0)`
#[doc(alias = "_0x57CF6D095691C719")]
#[doc(alias = "N_0x57CF6D095691C719")]
#[inline]
pub fn _0x57cf6d095691c719(p0: Any) -> bool {
    invoke(0x57CF6D095691C719, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0x581750061E0C2116` — Native ID `0x581750061E0C2116` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x581750061E0C2116`
/// - C++ signature: `void _0x581750061E0C2116(int p0, int p1)`
#[doc(alias = "_0x581750061E0C2116")]
#[doc(alias = "N_0x581750061E0C2116")]
#[inline]
pub fn _0x581750061e0c2116(p0: i32, p1: i32) {
    invoke(0x581750061E0C2116, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x5AABB75840D3E886` — Native ID `0x5AABB75840D3E886` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5AABB75840D3E886`
/// - C++ signature: `void _0x5AABB75840D3E886(int p0, Any p1, Any p2, Any p3, Any p4, int p5, BOOL p6, BOOL p7)`
#[doc(alias = "_0x5AABB75840D3E886")]
#[doc(alias = "N_0x5AABB75840D3E886")]
#[inline]
pub fn _0x5aabb75840d3e886(p0: i32, p1: Any, p2: Any, p3: Any, p4: Any, p5: i32, p6: bool, p7: bool) {
    invoke(0x5AABB75840D3E886, |args| {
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

/// `GRAPHICS::_0x60C3ABAF41CD75E1` — Native ID `0x60C3ABAF41CD75E1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x60C3ABAF41CD75E1`
/// - C++ signature: `float _0x60C3ABAF41CD75E1()`
#[doc(alias = "_0x60C3ABAF41CD75E1")]
#[doc(alias = "N_0x60C3ABAF41CD75E1")]
#[inline]
pub fn _0x60c3abaf41cd75e1() -> f32 {
    invoke(0x60C3ABAF41CD75E1, |_| {})
}

/// `GRAPHICS::_0x664F7B66A047DC8C` — Native ID `0x664F7B66A047DC8C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x664F7B66A047DC8C`
/// - C++ signature: `void _0x664F7B66A047DC8C(Entity p0)`
#[doc(alias = "_0x664F7B66A047DC8C")]
#[doc(alias = "N_0x664F7B66A047DC8C")]
#[inline]
pub fn _0x664f7b66a047dc8c(p0: Entity) {
    invoke(0x664F7B66A047DC8C, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0x6D8EA72D59D06D57` — Native ID `0x6D8EA72D59D06D57` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6D8EA72D59D06D57`
/// - C++ signature: `BOOL _0x6D8EA72D59D06D57(int p0, int p1, Any p2)`
#[doc(alias = "_0x6D8EA72D59D06D57")]
#[doc(alias = "N_0x6D8EA72D59D06D57")]
#[inline]
pub fn _0x6d8ea72d59d06d57(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x6D8EA72D59D06D57, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0x6EE1E720B7892B16` — Native ID `0x6EE1E720B7892B16` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6EE1E720B7892B16`
/// - C++ signature: `void _0x6EE1E720B7892B16(int p0, BOOL p1)`
#[doc(alias = "_0x6EE1E720B7892B16")]
#[doc(alias = "N_0x6EE1E720B7892B16")]
#[inline]
pub fn _0x6ee1e720b7892b16(p0: i32, p1: bool) {
    invoke(0x6EE1E720B7892B16, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x77949F0967B23000` — Native ID `0x77949F0967B23000` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x77949F0967B23000`
/// - C++ signature: `void _0x77949F0967B23000(int p0, int p1)`
#[doc(alias = "_0x77949F0967B23000")]
#[doc(alias = "N_0x77949F0967B23000")]
#[inline]
pub fn _0x77949f0967b23000(p0: i32, p1: i32) {
    invoke(0x77949F0967B23000, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x7DFC3475D2052D4E` — Native ID `0x7DFC3475D2052D4E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7DFC3475D2052D4E`
/// - C++ signature: `void _0x7DFC3475D2052D4E(int p0, int p1, int p2)`
#[doc(alias = "_0x7DFC3475D2052D4E")]
#[doc(alias = "N_0x7DFC3475D2052D4E")]
#[inline]
pub fn _0x7dfc3475d2052d4e(p0: i32, p1: i32, p2: i32) {
    invoke(0x7DFC3475D2052D4E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0x7EA9CE4910A25596` — Native ID `0x7EA9CE4910A25596` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7EA9CE4910A25596`
/// - C++ signature: `void _0x7EA9CE4910A25596(Any p0, Any p1, float p2, float p3, float p4, float p5, float p6, int p7, int p8, int p9, int p10, int p11, float p12, float p13, float p14, float p15)`
#[doc(alias = "_0x7EA9CE4910A25596")]
#[doc(alias = "N_0x7EA9CE4910A25596")]
#[inline]
pub fn _0x7ea9ce4910a25596(p0: Any, p1: Any, p2: f32, p3: f32, p4: f32, p5: f32, p6: f32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: f32, p13: f32, p14: f32, p15: f32) {
    invoke(0x7EA9CE4910A25596, |args| {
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
    })
}

/// `GRAPHICS::_0x83CD1CF74C1DBDBA` — Native ID `0x83CD1CF74C1DBDBA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x83CD1CF74C1DBDBA`
/// - C++ signature: `void _0x83CD1CF74C1DBDBA(int p0, int p1)`
#[doc(alias = "_0x83CD1CF74C1DBDBA")]
#[doc(alias = "N_0x83CD1CF74C1DBDBA")]
#[inline]
pub fn _0x83cd1cf74c1dbdba(p0: i32, p1: i32) {
    invoke(0x83CD1CF74C1DBDBA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x89076BDD80270C41` — Native ID `0x89076BDD80270C41` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x89076BDD80270C41`
/// - C++ signature: `int _0x89076BDD80270C41(int p0, Vector3 p1, float p2, float p3, float p4, float p5, float p6, float p7, float p8, Vector3 p9, float p10, float p11, BOOL p12, int p13, int p14)`
#[doc(alias = "_0x89076BDD80270C41")]
#[doc(alias = "N_0x89076BDD80270C41")]
#[inline]
pub fn _0x89076bdd80270c41(p0: i32, p1: Vector3, p2: f32, p3: f32, p4: f32, p5: f32, p6: f32, p7: f32, p8: f32, p9: Vector3, p10: f32, p11: f32, p12: bool, p13: i32, p14: i32) -> i32 {
    invoke(0x89076BDD80270C41, |args| {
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
    })
}

/// `GRAPHICS::_0x8B744E64C8395EDC` — Native ID `0x8B744E64C8395EDC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8B744E64C8395EDC`
/// - C++ signature: `void _0x8B744E64C8395EDC(Hash p0, BOOL p1)`
#[doc(alias = "_0x8B744E64C8395EDC")]
#[doc(alias = "N_0x8B744E64C8395EDC")]
#[inline]
pub fn _0x8b744e64c8395edc(p0: Hash, p1: bool) {
    invoke(0x8B744E64C8395EDC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x8D4DB9B0A2CE7065` — Native ID `0x8D4DB9B0A2CE7065` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8D4DB9B0A2CE7065`
/// - C++ signature: `void _0x8D4DB9B0A2CE7065(Any p0, Any p1, float p2, float p3, float p4, float p5, float p6, int p7, int p8, int p9, int p10, float p11, float p12, float p13, float p14)`
#[doc(alias = "_0x8D4DB9B0A2CE7065")]
#[doc(alias = "N_0x8D4DB9B0A2CE7065")]
#[inline]
pub fn _0x8d4db9b0a2ce7065(p0: Any, p1: Any, p2: f32, p3: f32, p4: f32, p5: f32, p6: f32, p7: i32, p8: i32, p9: i32, p10: i32, p11: f32, p12: f32, p13: f32, p14: f32) {
    invoke(0x8D4DB9B0A2CE7065, |args| {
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
    })
}

/// `GRAPHICS::_0x8D895E22CC55EBB1` — Native ID `0x8D895E22CC55EBB1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8D895E22CC55EBB1`
/// - C++ signature: `void _0x8D895E22CC55EBB1(Entity p0, Any p1)`
#[doc(alias = "_0x8D895E22CC55EBB1")]
#[doc(alias = "N_0x8D895E22CC55EBB1")]
#[inline]
pub fn _0x8d895e22cc55ebb1(p0: Entity, p1: Any) {
    invoke(0x8D895E22CC55EBB1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x8F3A432BAA08CFCE` — Native ID `0x8F3A432BAA08CFCE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F3A432BAA08CFCE`
/// - C++ signature: `int _0x8F3A432BAA08CFCE(Any p0)`
#[doc(alias = "_0x8F3A432BAA08CFCE")]
#[doc(alias = "N_0x8F3A432BAA08CFCE")]
#[inline]
pub fn _0x8f3a432baa08cfce(p0: Any) -> i32 {
    invoke(0x8F3A432BAA08CFCE, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0x918BC0E7BB2C0EA6` — Native ID `0x918BC0E7BB2C0EA6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x918BC0E7BB2C0EA6`
/// - C++ signature: `BOOL _0x918BC0E7BB2C0EA6(Entity p0, float p1)`
#[doc(alias = "_0x918BC0E7BB2C0EA6")]
#[doc(alias = "N_0x918BC0E7BB2C0EA6")]
#[inline]
pub fn _0x918bc0e7bb2c0ea6(p0: Entity, p1: f32) -> bool {
    invoke(0x918BC0E7BB2C0EA6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0x9F47B86CD5A28148` — Native ID `0x9F47B86CD5A28148` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9F47B86CD5A28148`
/// - C++ signature: `void _0x9F47B86CD5A28148(Any p0, int p1, float p2, float p3, float p4, float p5, float p6, int p7, int p8, int p9, int p10, float p11, float p12, float p13, float p14)`
#[doc(alias = "_0x9F47B86CD5A28148")]
#[doc(alias = "N_0x9F47B86CD5A28148")]
#[inline]
pub fn _0x9f47b86cd5a28148(p0: Any, p1: i32, p2: f32, p3: f32, p4: f32, p5: f32, p6: f32, p7: i32, p8: i32, p9: i32, p10: i32, p11: f32, p12: f32, p13: f32, p14: f32) {
    invoke(0x9F47B86CD5A28148, |args| {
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
    })
}

/// `GRAPHICS::_0xA1522E40CA1C2973` — Native ID `0xA1522E40CA1C2973` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA1522E40CA1C2973`
/// - C++ signature: `float _0xA1522E40CA1C2973()`
#[doc(alias = "_0xA1522E40CA1C2973")]
#[doc(alias = "N_0xA1522E40CA1C2973")]
#[inline]
pub fn _0xa1522e40ca1c2973() -> f32 {
    invoke(0xA1522E40CA1C2973, |_| {})
}

/// `GRAPHICS::_0xA199544B1C8095C8` — Native ID `0xA199544B1C8095C8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA199544B1C8095C8`
/// - C++ signature: `void _0xA199544B1C8095C8(Any p0, Vector3 p1, Vector3 p2, float p3, float p4, float p5)`
#[doc(alias = "_0xA199544B1C8095C8")]
#[doc(alias = "N_0xA199544B1C8095C8")]
#[inline]
pub fn _0xa199544b1c8095c8(p0: Any, p1: Vector3, p2: Vector3, p3: f32, p4: f32, p5: f32) {
    invoke(0xA199544B1C8095C8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `GRAPHICS::_0xA465BA109B2A16B7` — Native ID `0xA465BA109B2A16B7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA465BA109B2A16B7`
/// - C++ signature: `int _0xA465BA109B2A16B7(int p0, int p1)`
#[doc(alias = "_0xA465BA109B2A16B7")]
#[doc(alias = "N_0xA465BA109B2A16B7")]
#[inline]
pub fn _0xa465ba109b2a16b7(p0: i32, p1: i32) -> i32 {
    invoke(0xA465BA109B2A16B7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0xA639BE0BAF3CDDB1` — Native ID `0xA639BE0BAF3CDDB1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA639BE0BAF3CDDB1`
/// - C++ signature: `void _0xA639BE0BAF3CDDB1(Any p0)`
#[doc(alias = "_0xA639BE0BAF3CDDB1")]
#[doc(alias = "N_0xA639BE0BAF3CDDB1")]
#[inline]
pub fn _0xa639be0baf3cddb1(p0: Any) {
    invoke(0xA639BE0BAF3CDDB1, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xA88D9297C4D9358E` — Native ID `0xA88D9297C4D9358E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA88D9297C4D9358E`
/// - C++ signature: `void _0xA88D9297C4D9358E(int p0, int p1)`
#[doc(alias = "_0xA88D9297C4D9358E")]
#[doc(alias = "N_0xA88D9297C4D9358E")]
#[inline]
pub fn _0xa88d9297c4d9358e(p0: i32, p1: i32) {
    invoke(0xA88D9297C4D9358E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0xAC2DB18EE255D205` — Native ID `0xAC2DB18EE255D205` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAC2DB18EE255D205`
/// - C++ signature: `BOOL _0xAC2DB18EE255D205(int p0)`
#[doc(alias = "_0xAC2DB18EE255D205")]
#[doc(alias = "N_0xAC2DB18EE255D205")]
#[inline]
pub fn _0xac2db18ee255d205(p0: i32) -> bool {
    invoke(0xAC2DB18EE255D205, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xAF4381759A6B481F` — Native ID `0xAF4381759A6B481F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAF4381759A6B481F`
/// - C++ signature: `void _0xAF4381759A6B481F(Entity p0)`
#[doc(alias = "_0xAF4381759A6B481F")]
#[doc(alias = "N_0xAF4381759A6B481F")]
#[inline]
pub fn _0xaf4381759a6b481f(p0: Entity) {
    invoke(0xAF4381759A6B481F, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xB1E7B22CB8441C23` — Native ID `0xB1E7B22CB8441C23` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB1E7B22CB8441C23`
/// - C++ signature: `void _0xB1E7B22CB8441C23(int p0, BOOL p1, BOOL p2, Entity p3, int p4, Any p5)`
#[doc(alias = "_0xB1E7B22CB8441C23")]
#[doc(alias = "N_0xB1E7B22CB8441C23")]
#[inline]
pub fn _0xb1e7b22cb8441c23(p0: i32, p1: bool, p2: bool, p3: Entity, p4: i32, p5: Any) {
    invoke(0xB1E7B22CB8441C23, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `GRAPHICS::_0xB6FE1171701C7161` — Native ID `0xB6FE1171701C7161` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB6FE1171701C7161`
/// - C++ signature: `void _0xB6FE1171701C7161(int p0)`
#[doc(alias = "_0xB6FE1171701C7161")]
#[doc(alias = "N_0xB6FE1171701C7161")]
#[inline]
pub fn _0xb6fe1171701c7161(p0: i32) {
    invoke(0xB6FE1171701C7161, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xBA025254EF860BBA` — Native ID `0xBA025254EF860BBA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBA025254EF860BBA`
/// - C++ signature: `void _0xBA025254EF860BBA(int p0, int p1, BOOL p2)`
#[doc(alias = "_0xBA025254EF860BBA")]
#[doc(alias = "N_0xBA025254EF860BBA")]
#[inline]
pub fn _0xba025254ef860bba(p0: i32, p1: i32, p2: bool) {
    invoke(0xBA025254EF860BBA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0xBA22CF0CD6185A91` — Native ID `0xBA22CF0CD6185A91` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBA22CF0CD6185A91`
/// - C++ signature: `void _0xBA22CF0CD6185A91(int p0, int p1)`
#[doc(alias = "_0xBA22CF0CD6185A91")]
#[doc(alias = "N_0xBA22CF0CD6185A91")]
#[inline]
pub fn _0xba22cf0cd6185a91(p0: i32, p1: i32) {
    invoke(0xBA22CF0CD6185A91, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0xC1757ADC574E9000` — Native ID `0xC1757ADC574E9000` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC1757ADC574E9000`
/// - C++ signature: `void _0xC1757ADC574E9000()`
#[doc(alias = "_0xC1757ADC574E9000")]
#[doc(alias = "N_0xC1757ADC574E9000")]
#[inline]
pub fn _0xc1757adc574e9000() {
    invoke(0xC1757ADC574E9000, |_| {})
}

/// `GRAPHICS::_0xC46319F18F5AA1F3` — Native ID `0xC46319F18F5AA1F3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC46319F18F5AA1F3`
/// - C++ signature: `void _0xC46319F18F5AA1F3(int p0)`
#[doc(alias = "_0xC46319F18F5AA1F3")]
#[doc(alias = "N_0xC46319F18F5AA1F3")]
#[inline]
pub fn _0xc46319f18f5aa1f3(p0: i32) {
    invoke(0xC46319F18F5AA1F3, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xC98DB4FF5D1D01DF` — Native ID `0xC98DB4FF5D1D01DF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC98DB4FF5D1D01DF`
/// - C++ signature: `void _0xC98DB4FF5D1D01DF(Entity p0, Any p1, BOOL p2)`
#[doc(alias = "_0xC98DB4FF5D1D01DF")]
#[doc(alias = "N_0xC98DB4FF5D1D01DF")]
#[inline]
pub fn _0xc98db4ff5d1d01df(p0: Entity, p1: Any, p2: bool) {
    invoke(0xC98DB4FF5D1D01DF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0xC9A1158E603136A2` — Native ID `0xC9A1158E603136A2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC9A1158E603136A2`
/// - C++ signature: `void _0xC9A1158E603136A2(BOOL p0)`
#[doc(alias = "_0xC9A1158E603136A2")]
#[doc(alias = "N_0xC9A1158E603136A2")]
#[inline]
pub fn _0xc9a1158e603136a2(p0: bool) {
    invoke(0xC9A1158E603136A2, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xCA1DD9726ADFE8A4` — Native ID `0xCA1DD9726ADFE8A4` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCA1DD9726ADFE8A4`
/// - C++ signature: `void _0xCA1DD9726ADFE8A4(Entity p0, BOOL p1)`
#[doc(alias = "_0xCA1DD9726ADFE8A4")]
#[doc(alias = "N_0xCA1DD9726ADFE8A4")]
#[inline]
pub fn _0xca1dd9726adfe8a4(p0: Entity, p1: bool) {
    invoke(0xCA1DD9726ADFE8A4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0xCA831A2D6C5430B0` — Native ID `0xCA831A2D6C5430B0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCA831A2D6C5430B0`
/// - C++ signature: `void _0xCA831A2D6C5430B0(Entity p0, BOOL p1)`
#[doc(alias = "_0xCA831A2D6C5430B0")]
#[doc(alias = "N_0xCA831A2D6C5430B0")]
#[inline]
pub fn _0xca831a2d6c5430b0(p0: Entity, p1: bool) {
    invoke(0xCA831A2D6C5430B0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0xDDEAD1843B42BA2C` — Native ID `0xDDEAD1843B42BA2C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDDEAD1843B42BA2C`
/// - C++ signature: `void _0xDDEAD1843B42BA2C(int p0, int p1)`
#[doc(alias = "_0xDDEAD1843B42BA2C")]
#[doc(alias = "N_0xDDEAD1843B42BA2C")]
#[inline]
pub fn _0xddead1843b42ba2c(p0: i32, p1: i32) {
    invoke(0xDDEAD1843B42BA2C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_0xDF6B189FEBC2F881` — Native ID `0xDF6B189FEBC2F881` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDF6B189FEBC2F881`
/// - C++ signature: `void _0xDF6B189FEBC2F881(int p0)`
#[doc(alias = "_0xDF6B189FEBC2F881")]
#[doc(alias = "N_0xDF6B189FEBC2F881")]
#[inline]
pub fn _0xdf6b189febc2f881(p0: i32) {
    invoke(0xDF6B189FEBC2F881, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xE2BC8358B4D4E576` — Native ID `0xE2BC8358B4D4E576` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE2BC8358B4D4E576`
/// - C++ signature: `void _0xE2BC8358B4D4E576(float p0)`
#[doc(alias = "_0xE2BC8358B4D4E576")]
#[doc(alias = "N_0xE2BC8358B4D4E576")]
#[inline]
pub fn _0xe2bc8358b4d4e576(p0: f32) {
    invoke(0xE2BC8358B4D4E576, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xE2FA57BA011ABD92` — Native ID `0xE2FA57BA011ABD92` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE2FA57BA011ABD92`
/// - C++ signature: `void _0xE2FA57BA011ABD92(BOOL p0)`
#[doc(alias = "_0xE2FA57BA011ABD92")]
#[doc(alias = "N_0xE2FA57BA011ABD92")]
#[inline]
pub fn _0xe2fa57ba011abd92(p0: bool) {
    invoke(0xE2FA57BA011ABD92, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xE6A2A7B65BB06E72` — Native ID `0xE6A2A7B65BB06E72` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE6A2A7B65BB06E72`
/// - C++ signature: `void _0xE6A2A7B65BB06E72(Entity p0, int p1, BOOL p2, int p3, int p4, int p5, int p6, int p7, int p8, int p9, int p10)`
#[doc(alias = "_0xE6A2A7B65BB06E72")]
#[doc(alias = "N_0xE6A2A7B65BB06E72")]
#[inline]
pub fn _0xe6a2a7b65bb06e72(p0: Entity, p1: i32, p2: bool, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32) {
    invoke(0xE6A2A7B65BB06E72, |args| {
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

/// `GRAPHICS::_0xEA6B439C08E995B1` — Native ID `0xEA6B439C08E995B1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA6B439C08E995B1`
/// - C++ signature: `Entity _0xEA6B439C08E995B1(int p0)`
#[doc(alias = "_0xEA6B439C08E995B1")]
#[doc(alias = "N_0xEA6B439C08E995B1")]
#[inline]
pub fn _0xea6b439c08e995b1(p0: i32) -> Entity {
    invoke(0xEA6B439C08E995B1, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xEB4BDA9D2F48B992` — Native ID `0xEB4BDA9D2F48B992` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEB4BDA9D2F48B992`
/// - C++ signature: `void _0xEB4BDA9D2F48B992(float p0, float p1, float p2)`
#[doc(alias = "_0xEB4BDA9D2F48B992")]
#[doc(alias = "N_0xEB4BDA9D2F48B992")]
#[inline]
pub fn _0xeb4bda9d2f48b992(p0: f32, p1: f32, p2: f32) {
    invoke(0xEB4BDA9D2F48B992, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0xF109D710F4ED27E7` — Native ID `0xF109D710F4ED27E7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF109D710F4ED27E7`
/// - C++ signature: `void _0xF109D710F4ED27E7(Entity p0, int p1, int p2)`
#[doc(alias = "_0xF109D710F4ED27E7")]
#[doc(alias = "N_0xF109D710F4ED27E7")]
#[inline]
pub fn _0xf109d710f4ed27e7(p0: Entity, p1: i32, p2: i32) {
    invoke(0xF109D710F4ED27E7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0xF64ADA162607BAAB` — Native ID `0xF64ADA162607BAAB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF64ADA162607BAAB`
/// - C++ signature: `int _0xF64ADA162607BAAB(int p0, Vector3 p1, float p2, float p3, float p4, float p5, float p6, float p7, float p8, Vector3 p9, float p10, int p11, int p12)`
#[doc(alias = "_0xF64ADA162607BAAB")]
#[doc(alias = "N_0xF64ADA162607BAAB")]
#[inline]
pub fn _0xf64ada162607baab(p0: i32, p1: Vector3, p2: f32, p3: f32, p4: f32, p5: f32, p6: f32, p7: f32, p8: f32, p9: Vector3, p10: f32, p11: i32, p12: i32) -> i32 {
    invoke(0xF64ADA162607BAAB, |args| {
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

/// `GRAPHICS::_0xF87ECCFCBCE9C5B7` — Native ID `0xF87ECCFCBCE9C5B7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF87ECCFCBCE9C5B7`
/// - C++ signature: `void _0xF87ECCFCBCE9C5B7(int p0)`
#[doc(alias = "_0xF87ECCFCBCE9C5B7")]
#[doc(alias = "N_0xF87ECCFCBCE9C5B7")]
#[inline]
pub fn _0xf87eccfcbce9c5b7(p0: i32) {
    invoke(0xF87ECCFCBCE9C5B7, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_0xF9190E61D22BD052` — Native ID `0xF9190E61D22BD052` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF9190E61D22BD052`
/// - C++ signature: `Entity _0xF9190E61D22BD052(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_0xF9190E61D22BD052")]
#[doc(alias = "N_0xF9190E61D22BD052")]
#[inline]
pub fn _0xf9190e61d22bd052(p0: Entity, p1: bool, p2: bool) -> Entity {
    invoke(0xF9190E61D22BD052, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_0xFA642BD906057434` — Native ID `0xFA642BD906057434` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFA642BD906057434`
/// - C++ signature: `void _0xFA642BD906057434(int p0, int p1)`
#[doc(alias = "_0xFA642BD906057434")]
#[doc(alias = "N_0xFA642BD906057434")]
#[inline]
pub fn _0xfa642bd906057434(p0: i32, p1: i32) {
    invoke(0xFA642BD906057434, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_ADD_BLOOD_POOL` — Native ID `0x59FEB2B005D13387` (`guide`).
///
/// - FiveM Lua alias: `_AddBloodPool`
/// - C++ signature: `void _ADD_BLOOD_POOL(Vector3 p0, BOOL p1)`
#[doc(alias = "_ADD_BLOOD_POOL")]
#[doc(alias = "_AddBloodPool")]
#[inline]
pub fn _add_blood_pool(p0: Vector3, p1: bool) {
    invoke(0x59FEB2B005D13387, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_ADD_BLOOD_POOLS_FOR_PED` — Native ID `0x0C1416C020317316` (`guide`).
///
/// - FiveM Lua alias: `_AddBloodPoolsForPed`
/// - C++ signature: `void _ADD_BLOOD_POOLS_FOR_PED(Entity p0)`
#[doc(alias = "_ADD_BLOOD_POOLS_FOR_PED")]
#[doc(alias = "_AddBloodPoolsForPed")]
#[inline]
pub fn _add_blood_pools_for_ped(p0: Entity) {
    invoke(0x0C1416C020317316, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_ADD_BLOOD_POOLS_FOR_PED_WITH_PARAMS` — Native ID `0x9105B6B43CB611E1` (`guide`).
///
/// - FiveM Lua alias: `_AddBloodPoolsForPedWithParams`
/// - C++ signature: `void _ADD_BLOOD_POOLS_FOR_PED_WITH_PARAMS(Entity p0, float p1, float p2, float p3, int p4)`
#[doc(alias = "_ADD_BLOOD_POOLS_FOR_PED_WITH_PARAMS")]
#[doc(alias = "_AddBloodPoolsForPedWithParams")]
#[inline]
pub fn _add_blood_pools_for_ped_with_params(p0: Entity, p1: f32, p2: f32, p3: f32, p4: i32) {
    invoke(0x9105B6B43CB611E1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `GRAPHICS::_ADD_BLOOD_POOL_2` — Native ID `0x8A54239508F7D679` (`guide`).
///
/// - FiveM Lua alias: `_AddBloodPool2`
/// - C++ signature: `void _ADD_BLOOD_POOL_2(Vector3 p0, float p1, float p2, float p3, BOOL p4, float p5, BOOL p6)`
#[doc(alias = "_ADD_BLOOD_POOL_2")]
#[doc(alias = "_AddBloodPool2")]
#[inline]
pub fn _add_blood_pool_2(p0: Vector3, p1: f32, p2: f32, p3: f32, p4: bool, p5: f32, p6: bool) {
    invoke(0x8A54239508F7D679, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `GRAPHICS::_ADD_ENTITY_TO_ENTITY_MASK` — Native ID `0xEACAFCDC3907E032` (`guide`).
///
/// - FiveM Lua alias: `_AddEntityToEntityMask`
/// - C++ signature: `void _ADD_ENTITY_TO_ENTITY_MASK(Entity p0, int p1)`
#[doc(alias = "_ADD_ENTITY_TO_ENTITY_MASK")]
#[doc(alias = "_AddEntityToEntityMask")]
#[inline]
pub fn _add_entity_to_entity_mask(p0: Entity, p1: i32) {
    invoke(0xEACAFCDC3907E032, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_ADD_ENTITY_TO_ENTITY_MASK_WITH_INTENSITY` — Native ID `0xCAC3F6CA6A721426` (`guide`).
///
/// - FiveM Lua alias: `_AddEntityToEntityMaskWithIntensity`
/// - C++ signature: `void _ADD_ENTITY_TO_ENTITY_MASK_WITH_INTENSITY(Entity p0, int p1, float p2)`
#[doc(alias = "_ADD_ENTITY_TO_ENTITY_MASK_WITH_INTENSITY")]
#[doc(alias = "_AddEntityToEntityMaskWithIntensity")]
#[inline]
pub fn _add_entity_to_entity_mask_with_intensity(p0: Entity, p1: i32, p2: f32) {
    invoke(0xCAC3F6CA6A721426, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_ADD_VEG_MODIFIER_ZONE` — Native ID `0xE17466CC42CCDBD7` (`guide`).
///
/// - FiveM Lua alias: `_AddVegModifierZone`
/// - C++ signature: `int _ADD_VEG_MODIFIER_ZONE(int p0, int p1, int p2, Entity p3)`
#[doc(alias = "_ADD_VEG_MODIFIER_ZONE")]
#[doc(alias = "_AddVegModifierZone")]
#[inline]
pub fn _add_veg_modifier_zone(p0: i32, p1: i32, p2: i32, p3: Entity) -> i32 {
    invoke(0xE17466CC42CCDBD7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `GRAPHICS::_ANIMPOSTFX_GET_STACKHASH` — Native ID `0x6E0032647BD3336B` (`guide`).
///
/// - FiveM Lua alias: `_AnimpostfxGetStackhash`
/// - C++ signature: `Hash _ANIMPOSTFX_GET_STACKHASH(int p0)`
#[doc(alias = "_ANIMPOSTFX_GET_STACKHASH")]
#[doc(alias = "_AnimpostfxGetStackhash")]
#[inline]
pub fn _animpostfx_get_stackhash(p0: i32) -> Hash {
    invoke(0x6E0032647BD3336B, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_ANIMPOSTFX_IS_STACKHASH_PLAYING` — Native ID `0x651F95D81107C58A` (`guide`).
///
/// - FiveM Lua alias: `_AnimpostfxIsStackhashPlaying`
/// - C++ signature: `BOOL _ANIMPOSTFX_IS_STACKHASH_PLAYING(Hash p0)`
#[doc(alias = "_ANIMPOSTFX_IS_STACKHASH_PLAYING")]
#[doc(alias = "_AnimpostfxIsStackhashPlaying")]
#[inline]
pub fn _animpostfx_is_stackhash_playing(p0: Hash) -> bool {
    invoke(0x651F95D81107C58A, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_ANIMPOSTFX_PLAY_TAG` — Native ID `0x4750A74C6472A2B3` (`guide`).
///
/// - FiveM Lua alias: `_AnimpostfxPlayTag`
/// - C++ signature: `void _ANIMPOSTFX_PLAY_TAG(Hash p0)`
#[doc(alias = "_ANIMPOSTFX_PLAY_TAG")]
#[doc(alias = "_AnimpostfxPlayTag")]
#[inline]
pub fn _animpostfx_play_tag(p0: Hash) {
    invoke(0x4750A74C6472A2B3, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_ANIMPOSTFX_PRELOAD_POSTFX_BY_STACKHASH` — Native ID `0xD4042B270C1FC6CD` (`guide`).
///
/// - FiveM Lua alias: `_AnimpostfxPreloadPostfxByStackhash`
/// - C++ signature: `void _ANIMPOSTFX_PRELOAD_POSTFX_BY_STACKHASH(Hash p0)`
#[doc(alias = "_ANIMPOSTFX_PRELOAD_POSTFX_BY_STACKHASH")]
#[doc(alias = "_AnimpostfxPreloadPostfxByStackhash")]
#[inline]
pub fn _animpostfx_preload_postfx_by_stackhash(p0: Hash) {
    invoke(0xD4042B270C1FC6CD, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_ANIMPOSTFX_SET_POTENCY` — Native ID `0xE923AD9F068D0F54` (`guide`).
///
/// - FiveM Lua alias: `_AnimpostfxSetPotency`
/// - C++ signature: `void _ANIMPOSTFX_SET_POTENCY(int p0, int p1, float p2)`
#[doc(alias = "_ANIMPOSTFX_SET_POTENCY")]
#[doc(alias = "_AnimpostfxSetPotency")]
#[inline]
pub fn _animpostfx_set_potency(p0: i32, p1: i32, p2: f32) {
    invoke(0xE923AD9F068D0F54, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `GRAPHICS::_ANIMPOSTFX_SET_STRENGTH` — Native ID `0xA4D48DB9354B22D2` (`guide`).
///
/// - FiveM Lua alias: `_AnimpostfxSetStrength`
/// - C++ signature: `void _ANIMPOSTFX_SET_STRENGTH(int p0, float p1)`
#[doc(alias = "_ANIMPOSTFX_SET_STRENGTH")]
#[doc(alias = "_AnimpostfxSetStrength")]
#[inline]
pub fn _animpostfx_set_strength(p0: i32, p1: f32) {
    invoke(0xA4D48DB9354B22D2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_ANIMPOSTFX_STOP_STACKHASH_POSTFX` — Native ID `0x0A91EC79125A3413` (`guide`).
///
/// - FiveM Lua alias: `_AnimpostfxStopStackhashPostfx`
/// - C++ signature: `void _ANIMPOSTFX_STOP_STACKHASH_POSTFX(Hash p0)`
#[doc(alias = "_ANIMPOSTFX_STOP_STACKHASH_POSTFX")]
#[doc(alias = "_AnimpostfxStopStackhashPostfx")]
#[inline]
pub fn _animpostfx_stop_stackhash_postfx(p0: Hash) {
    invoke(0x0A91EC79125A3413, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_ANIMPOSTFX_STOP_TAG` — Native ID `0xABE54678528B3DD5` (`guide`).
///
/// - FiveM Lua alias: `_AnimpostfxStopTag`
/// - C++ signature: `void _ANIMPOSTFX_STOP_TAG(int p0)`
#[doc(alias = "_ANIMPOSTFX_STOP_TAG")]
#[doc(alias = "_AnimpostfxStopTag")]
#[inline]
pub fn _animpostfx_stop_tag(p0: i32) {
    invoke(0xABE54678528B3DD5, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_BLOCK_PICKUP_OBJECT_LIGHT` — Native ID `0xEE61E22EAF3EBCD7` (`guide`).
///
/// - FiveM Lua alias: `_BlockPickupObjectLight`
/// - C++ signature: `void _BLOCK_PICKUP_OBJECT_LIGHT(Entity p0, BOOL p1)`
#[doc(alias = "_BLOCK_PICKUP_OBJECT_LIGHT")]
#[doc(alias = "_BlockPickupObjectLight")]
#[inline]
pub fn _block_pickup_object_light(p0: Entity, p1: bool) {
    invoke(0xEE61E22EAF3EBCD7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_DISABLE_FAR_ARTIFICIAL_LIGHTS` — Native ID `0x953D811632D7B1D0` (`guide`).
///
/// - FiveM Lua alias: `_DisableFarArtificialLights`
/// - C++ signature: `void _DISABLE_FAR_ARTIFICIAL_LIGHTS(BOOL p0)`
#[doc(alias = "_DISABLE_FAR_ARTIFICIAL_LIGHTS")]
#[doc(alias = "_DisableFarArtificialLights")]
#[inline]
pub fn _disable_far_artificial_lights(p0: bool) {
    invoke(0x953D811632D7B1D0, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_GET_ASPECT_RATIO` — Native ID `0xF9F0FE6C20641BA6` (`verified-medium`).
///
/// - FiveM Lua alias: `_GetAspectRatio`
/// - C++ signature: `float _GET_ASPECT_RATIO()`
#[doc(alias = "_GET_ASPECT_RATIO")]
#[doc(alias = "_GetAspectRatio")]
#[inline]
pub fn _get_aspect_ratio() -> f32 {
    invoke(0xF9F0FE6C20641BA6, |_| {})
}

/// `GRAPHICS::_GET_CURRENT_NUMBER_OF_LOCAL_PHOTOS` — Native ID `0x84E2FFF3873A9475` (`guide`).
///
/// - FiveM Lua alias: `_GetCurrentNumberOfLocalPhotos`
/// - C++ signature: `int _GET_CURRENT_NUMBER_OF_LOCAL_PHOTOS()`
#[doc(alias = "_GET_CURRENT_NUMBER_OF_LOCAL_PHOTOS")]
#[doc(alias = "_GetCurrentNumberOfLocalPhotos")]
#[inline]
pub fn _get_current_number_of_local_photos() -> i32 {
    invoke(0x84E2FFF3873A9475, |_| {})
}

/// `GRAPHICS::_IS_TEXTURE_IN_DICT` — Native ID `0x42128CC45D5AE796` (`guide`).
///
/// - FiveM Lua alias: `_IsTextureInDict`
/// - C++ signature: `BOOL _IS_TEXTURE_IN_DICT(Any p0, Hash p1)`
#[doc(alias = "_IS_TEXTURE_IN_DICT")]
#[doc(alias = "_IsTextureInDict")]
#[inline]
pub fn _is_texture_in_dict(p0: Any, p1: Hash) -> bool {
    invoke(0x42128CC45D5AE796, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `GRAPHICS::_NUM_PIXELS_VISIBLE_AT_TRACKED_POINT` — Native ID `0x25901836201CCD5A` (`guide`).
///
/// - FiveM Lua alias: `_NumPixelsVisibleAtTrackedPoint`
/// - C++ signature: `int _NUM_PIXELS_VISIBLE_AT_TRACKED_POINT(int p0)`
#[doc(alias = "_NUM_PIXELS_VISIBLE_AT_TRACKED_POINT")]
#[doc(alias = "_NumPixelsVisibleAtTrackedPoint")]
#[inline]
pub fn _num_pixels_visible_at_tracked_point(p0: i32) -> i32 {
    invoke(0x25901836201CCD5A, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_REMOVE_ENTITY_FROM_ENTITY_MASK` — Native ID `0x800ACB87A9587917` (`guide`).
///
/// - FiveM Lua alias: `_RemoveEntityFromEntityMask`
/// - C++ signature: `void _REMOVE_ENTITY_FROM_ENTITY_MASK(Entity p0)`
#[doc(alias = "_REMOVE_ENTITY_FROM_ENTITY_MASK")]
#[doc(alias = "_RemoveEntityFromEntityMask")]
#[inline]
pub fn _remove_entity_from_entity_mask(p0: Entity) {
    invoke(0x800ACB87A9587917, |args| {
        push_arg(args, &p0);
    })
}

/// `GRAPHICS::_SET_LIGHTS_COLOR_FOR_ENTITY` — Native ID `0x9DD690B6913D5986` (`guide`).
///
/// - FiveM Lua alias: `_SetLightsColorForEntity`
/// - C++ signature: `void _SET_LIGHTS_COLOR_FOR_ENTITY(Entity p0, int p1, int p2, int p3)`
#[doc(alias = "_SET_LIGHTS_COLOR_FOR_ENTITY")]
#[doc(alias = "_SetLightsColorForEntity")]
#[inline]
pub fn _set_lights_color_for_entity(p0: Entity, p1: i32, p2: i32, p3: i32) {
    invoke(0x9DD690B6913D5986, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `GRAPHICS::_SET_LIGHTS_INTENSITY_FOR_ENTITY` — Native ID `0x53A80D1BF83F0785` (`guide`).
///
/// - FiveM Lua alias: `_SetLightsIntensityForEntity`
/// - C++ signature: `void _SET_LIGHTS_INTENSITY_FOR_ENTITY(Entity p0, float p1)`
#[doc(alias = "_SET_LIGHTS_INTENSITY_FOR_ENTITY")]
#[doc(alias = "_SetLightsIntensityForEntity")]
#[inline]
pub fn _set_lights_intensity_for_entity(p0: Entity, p1: f32) {
    invoke(0x53A80D1BF83F0785, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
