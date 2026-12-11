//! GTA VI `AUDIO` native functions (225 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `AUDIO::ACTIVATE_AUDIO_SLOWMO_MODE` — Native ID `0x45D148872FEFFA2D` (`corroborated`).
///
/// - FiveM Lua alias: `ActivateAudioSlowmoMode`
/// - C++ signature: `void ACTIVATE_AUDIO_SLOWMO_MODE(int p0)`
#[doc(alias = "ACTIVATE_AUDIO_SLOWMO_MODE")]
#[doc(alias = "ActivateAudioSlowmoMode")]
#[inline]
pub fn activate_audio_slowmo_mode(p0: i32) {
    invoke(0x45D148872FEFFA2D, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::ADD_ENTITY_TO_AUDIO_MIX_GROUP` — Native ID `0x6601767FEAC68C54` (`corroborated`).
///
/// - FiveM Lua alias: `AddEntityToAudioMixGroup`
/// - C++ signature: `void ADD_ENTITY_TO_AUDIO_MIX_GROUP(Entity p0, int p1, float p2)`
#[doc(alias = "ADD_ENTITY_TO_AUDIO_MIX_GROUP")]
#[doc(alias = "AddEntityToAudioMixGroup")]
#[inline]
pub fn add_entity_to_audio_mix_group(p0: Entity, p1: i32, p2: f32) {
    invoke(0x6601767FEAC68C54, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::ADD_PED_TO_CONVERSATION` — Native ID `0xBBC6A9186A260B43` (`corroborated`).
///
/// - FiveM Lua alias: `AddPedToConversation`
/// - C++ signature: `void ADD_PED_TO_CONVERSATION(int p0, Entity p1, int p2)`
#[doc(alias = "ADD_PED_TO_CONVERSATION")]
#[doc(alias = "AddPedToConversation")]
#[inline]
pub fn add_ped_to_conversation(p0: i32, p1: Entity, p2: i32) {
    invoke(0xBBC6A9186A260B43, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::AUDIO_IS_MUSIC_PLAYING` — Native ID `0xB01105C17BA003C5` (`corroborated`).
///
/// - FiveM Lua alias: `AudioIsMusicPlaying`
/// - C++ signature: `BOOL AUDIO_IS_MUSIC_PLAYING()`
#[doc(alias = "AUDIO_IS_MUSIC_PLAYING")]
#[doc(alias = "AudioIsMusicPlaying")]
#[inline]
pub fn audio_is_music_playing() -> bool {
    invoke(0xB01105C17BA003C5, |_| {})
}

/// `AUDIO::CANCEL_ALL_POLICE_REPORTS` — Native ID `0x898F4E904B06F050` (`corroborated`).
///
/// - FiveM Lua alias: `CancelAllPoliceReports`
/// - C++ signature: `void CANCEL_ALL_POLICE_REPORTS()`
#[doc(alias = "CANCEL_ALL_POLICE_REPORTS")]
#[doc(alias = "CancelAllPoliceReports")]
#[inline]
pub fn cancel_all_police_reports() {
    invoke(0x898F4E904B06F050, |_| {})
}

/// `AUDIO::CLEAR_CONVERSATION_HISTORY` — Native ID `0xE34E91B0CC2AE07F` (`corroborated`).
///
/// - FiveM Lua alias: `ClearConversationHistory`
/// - C++ signature: `void CLEAR_CONVERSATION_HISTORY()`
#[doc(alias = "CLEAR_CONVERSATION_HISTORY")]
#[doc(alias = "ClearConversationHistory")]
#[inline]
pub fn clear_conversation_history() {
    invoke(0xE34E91B0CC2AE07F, |_| {})
}

/// `AUDIO::CREATE_NEW_SCRIPTED_CONVERSATION` — Native ID `0xA8D551A92D36E5F4` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `CreateNewScriptedConversation`
/// - C++ signature: `BOOL CREATE_NEW_SCRIPTED_CONVERSATION(int p0)`
#[doc(alias = "CREATE_NEW_SCRIPTED_CONVERSATION")]
#[doc(alias = "CreateNewScriptedConversation")]
#[inline]
pub fn create_new_scripted_conversation(p0: i32) -> bool {
    invoke(0xA8D551A92D36E5F4, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::DEACTIVATE_AUDIO_SLOWMO_MODE` — Native ID `0x4CD9D3A92239CA2A` (`corroborated`).
///
/// - FiveM Lua alias: `DeactivateAudioSlowmoMode`
/// - C++ signature: `void DEACTIVATE_AUDIO_SLOWMO_MODE(int p0)`
#[doc(alias = "DEACTIVATE_AUDIO_SLOWMO_MODE")]
#[doc(alias = "DeactivateAudioSlowmoMode")]
#[inline]
pub fn deactivate_audio_slowmo_mode(p0: i32) {
    invoke(0x4CD9D3A92239CA2A, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::DISABLE_PED_PAIN_AUDIO` — Native ID `0x6BF04F17565BE3E1` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `DisablePedPainAudio`
/// - C++ signature: `void DISABLE_PED_PAIN_AUDIO(Entity p0, BOOL p1)`
#[doc(alias = "DISABLE_PED_PAIN_AUDIO")]
#[doc(alias = "DisablePedPainAudio")]
#[inline]
pub fn disable_ped_pain_audio(p0: Entity, p1: bool) {
    invoke(0x6BF04F17565BE3E1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED` — Native ID `0x686575CC36EAAA0C` (`inferred-medium`).
///
/// - FiveM Lua alias: `DoesContextExistForThisPed`
/// - C++ signature: `BOOL DOES_CONTEXT_EXIST_FOR_THIS_PED(Entity p0, Hash p1, BOOL p2)`
#[doc(alias = "DOES_CONTEXT_EXIST_FOR_THIS_PED")]
#[doc(alias = "DoesContextExistForThisPed")]
#[inline]
pub fn does_context_exist_for_this_ped(p0: Entity, p1: Hash, p2: bool) -> bool {
    invoke(0x686575CC36EAAA0C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::DOES_PLAYER_VEH_HAVE_RADIO` — Native ID `0x0045375EEF69681D` (`corroborated`).
///
/// - FiveM Lua alias: `DoesPlayerVehHaveRadio`
/// - C++ signature: `BOOL DOES_PLAYER_VEH_HAVE_RADIO()`
#[doc(alias = "DOES_PLAYER_VEH_HAVE_RADIO")]
#[doc(alias = "DoesPlayerVehHaveRadio")]
#[inline]
pub fn does_player_veh_have_radio() -> bool {
    invoke(0x0045375EEF69681D, |_| {})
}

/// `AUDIO::ENABLE_STALL_WARNING_SOUNDS` — Native ID `0x9808304D3EA6F829` (`corroborated`).
///
/// - FiveM Lua alias: `EnableStallWarningSounds`
/// - C++ signature: `void ENABLE_STALL_WARNING_SOUNDS(Entity p0, BOOL p1)`
#[doc(alias = "ENABLE_STALL_WARNING_SOUNDS")]
#[doc(alias = "EnableStallWarningSounds")]
#[inline]
pub fn enable_stall_warning_sounds(p0: Entity, p1: bool) {
    invoke(0x9808304D3EA6F829, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::GET_AMBIENT_VOICE_NAME_HASH` — Native ID `0xAB0564C417F0A05F` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetAmbientVoiceNameHash`
/// - C++ signature: `Hash GET_AMBIENT_VOICE_NAME_HASH(Entity p0)`
#[doc(alias = "GET_AMBIENT_VOICE_NAME_HASH")]
#[doc(alias = "GetAmbientVoiceNameHash")]
#[inline]
pub fn get_ambient_voice_name_hash(p0: Entity) -> Hash {
    invoke(0xAB0564C417F0A05F, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::GET_CURRENT_SCRIPTED_CONVERSATION_LINE` — Native ID `0x76F3D6A5B7FCA811` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `GetCurrentScriptedConversationLine`
/// - C++ signature: `int GET_CURRENT_SCRIPTED_CONVERSATION_LINE(int p0)`
#[doc(alias = "GET_CURRENT_SCRIPTED_CONVERSATION_LINE")]
#[doc(alias = "GetCurrentScriptedConversationLine")]
#[inline]
pub fn get_current_scripted_conversation_line(p0: i32) -> i32 {
    invoke(0x76F3D6A5B7FCA811, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::GET_MUSIC_PLAYTIME` — Native ID `0x3BEBAF84185F2DC2` (`corroborated`).
///
/// - FiveM Lua alias: `GetMusicPlaytime`
/// - C++ signature: `int GET_MUSIC_PLAYTIME()`
#[doc(alias = "GET_MUSIC_PLAYTIME")]
#[doc(alias = "GetMusicPlaytime")]
#[inline]
pub fn get_music_playtime() -> i32 {
    invoke(0x3BEBAF84185F2DC2, |_| {})
}

/// `AUDIO::GET_NUM_UNLOCKED_RADIO_STATIONS` — Native ID `0xAF1FE2180E9DF134` (`corroborated`).
///
/// - FiveM Lua alias: `GetNumUnlockedRadioStations`
/// - C++ signature: `int GET_NUM_UNLOCKED_RADIO_STATIONS()`
#[doc(alias = "GET_NUM_UNLOCKED_RADIO_STATIONS")]
#[doc(alias = "GetNumUnlockedRadioStations")]
#[inline]
pub fn get_num_unlocked_radio_stations() -> i32 {
    invoke(0xAF1FE2180E9DF134, |_| {})
}

/// `AUDIO::GET_PLAYER_RADIO_STATION_GENRE` — Native ID `0x0329D4DB2FC4C2D5` (`inferred-medium`).
///
/// - FiveM Lua alias: `GetPlayerRadioStationGenre`
/// - C++ signature: `int GET_PLAYER_RADIO_STATION_GENRE()`
#[doc(alias = "GET_PLAYER_RADIO_STATION_GENRE")]
#[doc(alias = "GetPlayerRadioStationGenre")]
#[inline]
pub fn get_player_radio_station_genre() -> i32 {
    invoke(0x0329D4DB2FC4C2D5, |_| {})
}

/// `AUDIO::GET_PLAYER_RADIO_STATION_INDEX` — Native ID `0x3F95236C1750883B` (`corroborated`).
///
/// - FiveM Lua alias: `GetPlayerRadioStationIndex`
/// - C++ signature: `int GET_PLAYER_RADIO_STATION_INDEX()`
#[doc(alias = "GET_PLAYER_RADIO_STATION_INDEX")]
#[doc(alias = "GetPlayerRadioStationIndex")]
#[inline]
pub fn get_player_radio_station_index() -> i32 {
    invoke(0x3F95236C1750883B, |_| {})
}

/// `AUDIO::GET_RADIO_STATION_NAME` — Native ID `0xFB9357464D7135EA` (`corroborated`).
///
/// - FiveM Lua alias: `GetRadioStationName`
/// - C++ signature: `int GET_RADIO_STATION_NAME(int p0)`
#[doc(alias = "GET_RADIO_STATION_NAME")]
#[doc(alias = "GetRadioStationName")]
#[inline]
pub fn get_radio_station_name(p0: i32) -> i32 {
    invoke(0xFB9357464D7135EA, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::IS_AMBIENT_SPEECH_DISABLED` — Native ID `0x95D3C0006CD3D2F6` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsAmbientSpeechDisabled`
/// - C++ signature: `BOOL IS_AMBIENT_SPEECH_DISABLED(Entity p0)`
#[doc(alias = "IS_AMBIENT_SPEECH_DISABLED")]
#[doc(alias = "IsAmbientSpeechDisabled")]
#[inline]
pub fn is_ambient_speech_disabled(p0: Entity) -> bool {
    invoke(0x95D3C0006CD3D2F6, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::IS_AMBIENT_SPEECH_PLAYING` — Native ID `0x66F840526F8D374B` (`corroborated`).
///
/// - FiveM Lua alias: `IsAmbientSpeechPlaying`
/// - C++ signature: `BOOL IS_AMBIENT_SPEECH_PLAYING(Entity p0)`
#[doc(alias = "IS_AMBIENT_SPEECH_PLAYING")]
#[doc(alias = "IsAmbientSpeechPlaying")]
#[inline]
pub fn is_ambient_speech_playing(p0: Entity) -> bool {
    invoke(0x66F840526F8D374B, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::IS_ANY_SPEECH_PLAYING` — Native ID `0xA05C61368D6F8DCA` (`corroborated`).
///
/// - FiveM Lua alias: `IsAnySpeechPlaying`
/// - C++ signature: `BOOL IS_ANY_SPEECH_PLAYING(Entity p0)`
#[doc(alias = "IS_ANY_SPEECH_PLAYING")]
#[doc(alias = "IsAnySpeechPlaying")]
#[inline]
pub fn is_any_speech_playing(p0: Entity) -> bool {
    invoke(0xA05C61368D6F8DCA, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::IS_AUDIO_SCENE_ACTIVE` — Native ID `0x5BFCB7262F8CF3E0` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsAudioSceneActive`
/// - C++ signature: `BOOL IS_AUDIO_SCENE_ACTIVE(int p0)`
#[doc(alias = "IS_AUDIO_SCENE_ACTIVE")]
#[doc(alias = "IsAudioSceneActive")]
#[inline]
pub fn is_audio_scene_active(p0: i32) -> bool {
    invoke(0x5BFCB7262F8CF3E0, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::IS_MISSION_NEWS_STORY_UNLOCKED` — Native ID `0xA4B4E78B991B640A` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsMissionNewsStoryUnlocked`
/// - C++ signature: `BOOL IS_MISSION_NEWS_STORY_UNLOCKED(int p0)`
#[doc(alias = "IS_MISSION_NEWS_STORY_UNLOCKED")]
#[doc(alias = "IsMissionNewsStoryUnlocked")]
#[inline]
pub fn is_mission_news_story_unlocked(p0: i32) -> bool {
    invoke(0xA4B4E78B991B640A, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::IS_PED_IN_CURRENT_CONVERSATION` — Native ID `0xE70BFDF3FB616C80` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedInCurrentConversation`
/// - C++ signature: `BOOL IS_PED_IN_CURRENT_CONVERSATION(int p0, Entity p1, BOOL p2)`
#[doc(alias = "IS_PED_IN_CURRENT_CONVERSATION")]
#[doc(alias = "IsPedInCurrentConversation")]
#[inline]
pub fn is_ped_in_current_conversation(p0: i32, p1: Entity, p2: bool) -> bool {
    invoke(0xE70BFDF3FB616C80, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::IS_RADIO_RETUNING` — Native ID `0xB5DEB19A5EAE58C6` (`corroborated`).
///
/// - FiveM Lua alias: `IsRadioRetuning`
/// - C++ signature: `BOOL IS_RADIO_RETUNING()`
#[doc(alias = "IS_RADIO_RETUNING")]
#[doc(alias = "IsRadioRetuning")]
#[inline]
pub fn is_radio_retuning() -> bool {
    invoke(0xB5DEB19A5EAE58C6, |_| {})
}

/// `AUDIO::IS_SCRIPTED_CONVERSATION_LOADED` — Native ID `0x858898C820F2AB41` (`corroborated`).
///
/// - FiveM Lua alias: `IsScriptedConversationLoaded`
/// - C++ signature: `BOOL IS_SCRIPTED_CONVERSATION_LOADED(int p0)`
#[doc(alias = "IS_SCRIPTED_CONVERSATION_LOADED")]
#[doc(alias = "IsScriptedConversationLoaded")]
#[inline]
pub fn is_scripted_conversation_loaded(p0: i32) -> bool {
    invoke(0x858898C820F2AB41, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::IS_SCRIPTED_CONVERSATION_PLAYING` — Native ID `0xD099E30AE1338986` (`corroborated`).
///
/// - FiveM Lua alias: `IsScriptedConversationPlaying`
/// - C++ signature: `BOOL IS_SCRIPTED_CONVERSATION_PLAYING(int p0)`
#[doc(alias = "IS_SCRIPTED_CONVERSATION_PLAYING")]
#[doc(alias = "IsScriptedConversationPlaying")]
#[inline]
pub fn is_scripted_conversation_playing(p0: i32) -> bool {
    invoke(0xD099E30AE1338986, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::IS_SCRIPTED_SPEECH_PLAYING` — Native ID `0x338F7B0B33655E72` (`corroborated`).
///
/// - FiveM Lua alias: `IsScriptedSpeechPlaying`
/// - C++ signature: `BOOL IS_SCRIPTED_SPEECH_PLAYING(Entity p0)`
#[doc(alias = "IS_SCRIPTED_SPEECH_PLAYING")]
#[doc(alias = "IsScriptedSpeechPlaying")]
#[inline]
pub fn is_scripted_speech_playing(p0: Entity) -> bool {
    invoke(0x338F7B0B33655E72, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::PAUSE_SCRIPTED_CONVERSATION` — Native ID `0x9328D4ED7ACF5288` (`corroborated`).
///
/// - FiveM Lua alias: `PauseScriptedConversation`
/// - C++ signature: `void PAUSE_SCRIPTED_CONVERSATION(int p0, BOOL p1, BOOL p2, BOOL p3, BOOL p4)`
#[doc(alias = "PAUSE_SCRIPTED_CONVERSATION")]
#[doc(alias = "PauseScriptedConversation")]
#[inline]
pub fn pause_scripted_conversation(p0: i32, p1: bool, p2: bool, p3: bool, p4: bool) {
    invoke(0x9328D4ED7ACF5288, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `AUDIO::PLAY_AMBIENT_SPEECH_FROM_POSITION_NATIVE` — Native ID `0x12CC81BA129BFFE8` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `PlayAmbientSpeechFromPositionNative`
/// - C++ signature: `BOOL PLAY_AMBIENT_SPEECH_FROM_POSITION_NATIVE(Vector3 p0, Any p1)`
#[doc(alias = "PLAY_AMBIENT_SPEECH_FROM_POSITION_NATIVE")]
#[doc(alias = "PlayAmbientSpeechFromPositionNative")]
#[inline]
pub fn play_ambient_speech_from_position_native(p0: Vector3, p1: Any) -> bool {
    invoke(0x12CC81BA129BFFE8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::PLAY_PAIN` — Native ID `0xFC75A31343651E99` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `PlayPain`
/// - C++ signature: `void PLAY_PAIN(Entity p0, int p1, float p2, BOOL p3, BOOL p4)`
#[doc(alias = "PLAY_PAIN")]
#[doc(alias = "PlayPain")]
#[inline]
pub fn play_pain(p0: Entity, p1: i32, p2: f32, p3: bool, p4: bool) {
    invoke(0xFC75A31343651E99, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE` — Native ID `0xD72BDB9D71FB0122` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `PlayPedAmbientSpeechNative`
/// - C++ signature: `BOOL PLAY_PED_AMBIENT_SPEECH_NATIVE(Entity p0, Any p1)`
#[doc(alias = "PLAY_PED_AMBIENT_SPEECH_NATIVE")]
#[doc(alias = "PlayPedAmbientSpeechNative")]
#[inline]
pub fn play_ped_ambient_speech_native(p0: Entity, p1: Any) -> bool {
    invoke(0xD72BDB9D71FB0122, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::RELEASE_SCRIPT_AUDIO_BANK` — Native ID `0x1AED1E50F066E3A8` (`inferred-medium`).
///
/// - FiveM Lua alias: `ReleaseScriptAudioBank`
/// - C++ signature: `void RELEASE_SCRIPT_AUDIO_BANK()`
#[doc(alias = "RELEASE_SCRIPT_AUDIO_BANK")]
#[doc(alias = "ReleaseScriptAudioBank")]
#[inline]
pub fn release_script_audio_bank() {
    invoke(0x1AED1E50F066E3A8, |_| {})
}

/// `AUDIO::REMOVE_ENTITY_FROM_AUDIO_MIX_GROUP` — Native ID `0x3BE0D15FE714B730` (`corroborated`).
///
/// - FiveM Lua alias: `RemoveEntityFromAudioMixGroup`
/// - C++ signature: `void REMOVE_ENTITY_FROM_AUDIO_MIX_GROUP(Entity p0, float p1)`
#[doc(alias = "REMOVE_ENTITY_FROM_AUDIO_MIX_GROUP")]
#[doc(alias = "RemoveEntityFromAudioMixGroup")]
#[inline]
pub fn remove_entity_from_audio_mix_group(p0: Entity, p1: f32) {
    invoke(0x3BE0D15FE714B730, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::RESTART_SCRIPTED_CONVERSATION` — Native ID `0xE7E736536514D7A2` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `RestartScriptedConversation`
/// - C++ signature: `void RESTART_SCRIPTED_CONVERSATION(int p0)`
#[doc(alias = "RESTART_SCRIPTED_CONVERSATION")]
#[doc(alias = "RestartScriptedConversation")]
#[inline]
pub fn restart_scripted_conversation(p0: i32) {
    invoke(0xE7E736536514D7A2, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::SET_AMBIENT_ZONE_STATE` — Native ID `0xAFF7A1B9425F81A6` (`corroborated`).
///
/// - FiveM Lua alias: `SetAmbientZoneState`
/// - C++ signature: `void SET_AMBIENT_ZONE_STATE(int p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_AMBIENT_ZONE_STATE")]
#[doc(alias = "SetAmbientZoneState")]
#[inline]
pub fn set_ambient_zone_state(p0: i32, p1: bool, p2: bool) {
    invoke(0xAFF7A1B9425F81A6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::SET_ENTITY_FOR_NULL_CONV_PED` — Native ID `0x0CC9F90A76D49547` (`corroborated`).
///
/// - FiveM Lua alias: `SetEntityForNullConvPed`
/// - C++ signature: `void SET_ENTITY_FOR_NULL_CONV_PED(int p0, Hash p1, Entity p2)`
#[doc(alias = "SET_ENTITY_FOR_NULL_CONV_PED")]
#[doc(alias = "SetEntityForNullConvPed")]
#[inline]
pub fn set_entity_for_null_conv_ped(p0: i32, p1: Hash, p2: Entity) {
    invoke(0x0CC9F90A76D49547, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::SET_HORN_ENABLED` — Native ID `0xF7A6B2F189297C3E` (`corroborated`).
///
/// - FiveM Lua alias: `SetHornEnabled`
/// - C++ signature: `void SET_HORN_ENABLED(Entity p0, BOOL p1)`
#[doc(alias = "SET_HORN_ENABLED")]
#[doc(alias = "SetHornEnabled")]
#[inline]
pub fn set_horn_enabled(p0: Entity, p1: bool) {
    invoke(0xF7A6B2F189297C3E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::SET_IS_SCRIPTED_SPEECH_DISABLED` — Native ID `0x1CEEAF1D4D21C514` (`corroborated`).
///
/// - FiveM Lua alias: `SetIsScriptedSpeechDisabled`
/// - C++ signature: `void SET_IS_SCRIPTED_SPEECH_DISABLED(Entity p0, BOOL p1)`
#[doc(alias = "SET_IS_SCRIPTED_SPEECH_DISABLED")]
#[doc(alias = "SetIsScriptedSpeechDisabled")]
#[inline]
pub fn set_is_scripted_speech_disabled(p0: Entity, p1: bool) {
    invoke(0x1CEEAF1D4D21C514, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::SET_POSITION_FOR_NULL_CONV_PED` — Native ID `0x0D0F4AF9CC1C3939` (`corroborated`).
///
/// - FiveM Lua alias: `SetPositionForNullConvPed`
/// - C++ signature: `void SET_POSITION_FOR_NULL_CONV_PED(int p0, int p1, Vector3 p2)`
#[doc(alias = "SET_POSITION_FOR_NULL_CONV_PED")]
#[doc(alias = "SetPositionForNullConvPed")]
#[inline]
pub fn set_position_for_null_conv_ped(p0: i32, p1: i32, p2: Vector3) {
    invoke(0x0D0F4AF9CC1C3939, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::SET_SIREN_BYPASS_MP_DRIVER_CHECK` — Native ID `0x04D0F85B323D4C0B` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetSirenBypassMpDriverCheck`
/// - C++ signature: `void SET_SIREN_BYPASS_MP_DRIVER_CHECK(Entity p0, BOOL p1)`
#[doc(alias = "SET_SIREN_BYPASS_MP_DRIVER_CHECK")]
#[doc(alias = "SetSirenBypassMpDriverCheck")]
#[inline]
pub fn set_siren_bypass_mp_driver_check(p0: Entity, p1: bool) {
    invoke(0x04D0F85B323D4C0B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::SET_SIREN_WITH_NO_DRIVER` — Native ID `0x4691430DE010F97C` (`corroborated`).
///
/// - FiveM Lua alias: `SetSirenWithNoDriver`
/// - C++ signature: `void SET_SIREN_WITH_NO_DRIVER(Entity p0, BOOL p1)`
#[doc(alias = "SET_SIREN_WITH_NO_DRIVER")]
#[doc(alias = "SetSirenWithNoDriver")]
#[inline]
pub fn set_siren_with_no_driver(p0: Entity, p1: bool) {
    invoke(0x4691430DE010F97C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::SET_VEHICLE_CONVERSATIONS_PERSIST` — Native ID `0x13832A0BA744C884` (`corroborated`).
///
/// - FiveM Lua alias: `SetVehicleConversationsPersist`
/// - C++ signature: `void SET_VEHICLE_CONVERSATIONS_PERSIST(BOOL p0, BOOL p1, BOOL p2)`
#[doc(alias = "SET_VEHICLE_CONVERSATIONS_PERSIST")]
#[doc(alias = "SetVehicleConversationsPersist")]
#[inline]
pub fn set_vehicle_conversations_persist(p0: bool, p1: bool, p2: bool) {
    invoke(0x13832A0BA744C884, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::SET_VEH_HAS_NORMAL_RADIO` — Native ID `0xF407B85AD006F6F0` (`inferred-medium`).
///
/// - FiveM Lua alias: `SetVehHasNormalRadio`
/// - C++ signature: `void SET_VEH_HAS_NORMAL_RADIO(Entity p0)`
#[doc(alias = "SET_VEH_HAS_NORMAL_RADIO")]
#[doc(alias = "SetVehHasNormalRadio")]
#[inline]
pub fn set_veh_has_normal_radio(p0: Entity) {
    invoke(0xF407B85AD006F6F0, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::SKIP_RADIO_FORWARD` — Native ID `0x71D163DA92244226` (`corroborated`).
///
/// - FiveM Lua alias: `SkipRadioForward`
/// - C++ signature: `void SKIP_RADIO_FORWARD()`
#[doc(alias = "SKIP_RADIO_FORWARD")]
#[doc(alias = "SkipRadioForward")]
#[inline]
pub fn skip_radio_forward() {
    invoke(0x71D163DA92244226, |_| {})
}

/// `AUDIO::SKIP_TO_NEXT_SCRIPTED_CONVERSATION_LINE` — Native ID `0x859E14FF699C0194` (`corroborated`).
///
/// - FiveM Lua alias: `SkipToNextScriptedConversationLine`
/// - C++ signature: `void SKIP_TO_NEXT_SCRIPTED_CONVERSATION_LINE(int p0)`
#[doc(alias = "SKIP_TO_NEXT_SCRIPTED_CONVERSATION_LINE")]
#[doc(alias = "SkipToNextScriptedConversationLine")]
#[inline]
pub fn skip_to_next_scripted_conversation_line(p0: i32) {
    invoke(0x859E14FF699C0194, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::STOP_CURRENT_PLAYING_AMBIENT_SPEECH` — Native ID `0x90F124F047413F35` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `StopCurrentPlayingAmbientSpeech`
/// - C++ signature: `void STOP_CURRENT_PLAYING_AMBIENT_SPEECH(Entity p0, int p1)`
#[doc(alias = "STOP_CURRENT_PLAYING_AMBIENT_SPEECH")]
#[doc(alias = "StopCurrentPlayingAmbientSpeech")]
#[inline]
pub fn stop_current_playing_ambient_speech(p0: Entity, p1: i32) {
    invoke(0x90F124F047413F35, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::STOP_CURRENT_PLAYING_SPEECH` — Native ID `0x907E26F2862D0F19` (`corroborated`).
///
/// - FiveM Lua alias: `StopCurrentPlayingSpeech`
/// - C++ signature: `void STOP_CURRENT_PLAYING_SPEECH(Entity p0, int p1)`
#[doc(alias = "STOP_CURRENT_PLAYING_SPEECH")]
#[doc(alias = "StopCurrentPlayingSpeech")]
#[inline]
pub fn stop_current_playing_speech(p0: Entity, p1: i32) {
    invoke(0x907E26F2862D0F19, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::STOP_PED_SPEAKING` — Native ID `0xAADF1C2C629B28BF` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `StopPedSpeaking`
/// - C++ signature: `void STOP_PED_SPEAKING(Entity p0, BOOL p1)`
#[doc(alias = "STOP_PED_SPEAKING")]
#[doc(alias = "StopPedSpeaking")]
#[inline]
pub fn stop_ped_speaking(p0: Entity, p1: bool) {
    invoke(0xAADF1C2C629B28BF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::STOP_SCRIPTED_CONVERSATION` — Native ID `0xACBAA14528621104` (`corroborated`).
///
/// - FiveM Lua alias: `StopScriptedConversation`
/// - C++ signature: `int STOP_SCRIPTED_CONVERSATION(int p0, BOOL p1, BOOL p2)`
#[doc(alias = "STOP_SCRIPTED_CONVERSATION")]
#[doc(alias = "StopScriptedConversation")]
#[inline]
pub fn stop_scripted_conversation(p0: i32, p1: bool, p2: bool) -> i32 {
    invoke(0xACBAA14528621104, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::UNLOCK_MISSION_NEWS_STORY` — Native ID `0xDB74D23E4E9A5483` (`corroborated`).
///
/// - FiveM Lua alias: `UnlockMissionNewsStory`
/// - C++ signature: `void UNLOCK_MISSION_NEWS_STORY(int p0)`
#[doc(alias = "UNLOCK_MISSION_NEWS_STORY")]
#[doc(alias = "UnlockMissionNewsStory")]
#[inline]
pub fn unlock_mission_news_story(p0: i32) {
    invoke(0xDB74D23E4E9A5483, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::USE_FOOTSTEP_SCRIPT_SWEETENERS` — Native ID `0xAE2EBD5AE0226149` (`inferred-medium`).
///
/// - FiveM Lua alias: `UseFootstepScriptSweeteners`
/// - C++ signature: `void USE_FOOTSTEP_SCRIPT_SWEETENERS(Entity p0, int p1, Hash p2)`
#[doc(alias = "USE_FOOTSTEP_SCRIPT_SWEETENERS")]
#[doc(alias = "UseFootstepScriptSweeteners")]
#[inline]
pub fn use_footstep_script_sweeteners(p0: Entity, p1: i32, p2: Hash) {
    invoke(0xAE2EBD5AE0226149, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x0207ADBAA8BE3B91` — Native ID `0x0207ADBAA8BE3B91` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0207ADBAA8BE3B91`
/// - C++ signature: `void _0x0207ADBAA8BE3B91(Any p0, int p1)`
#[doc(alias = "_0x0207ADBAA8BE3B91")]
#[doc(alias = "N_0x0207ADBAA8BE3B91")]
#[inline]
pub fn _0x0207adbaa8be3b91(p0: Any, p1: i32) {
    invoke(0x0207ADBAA8BE3B91, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x05E7E4A941827EB3` — Native ID `0x05E7E4A941827EB3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x05E7E4A941827EB3`
/// - C++ signature: `void _0x05E7E4A941827EB3()`
#[doc(alias = "_0x05E7E4A941827EB3")]
#[doc(alias = "N_0x05E7E4A941827EB3")]
#[inline]
pub fn _0x05e7e4a941827eb3() {
    invoke(0x05E7E4A941827EB3, |_| {})
}

/// `AUDIO::_0x06400395719392FD` — Native ID `0x06400395719392FD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x06400395719392FD`
/// - C++ signature: `void _0x06400395719392FD(int p0)`
#[doc(alias = "_0x06400395719392FD")]
#[doc(alias = "N_0x06400395719392FD")]
#[inline]
pub fn _0x06400395719392fd(p0: i32) {
    invoke(0x06400395719392FD, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x07A9CA3BC0D587C8` — Native ID `0x07A9CA3BC0D587C8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x07A9CA3BC0D587C8`
/// - C++ signature: `BOOL _0x07A9CA3BC0D587C8(int p0)`
#[doc(alias = "_0x07A9CA3BC0D587C8")]
#[doc(alias = "N_0x07A9CA3BC0D587C8")]
#[inline]
pub fn _0x07a9ca3bc0d587c8(p0: i32) -> bool {
    invoke(0x07A9CA3BC0D587C8, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x091882DE52B6EA54` — Native ID `0x091882DE52B6EA54` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x091882DE52B6EA54`
/// - C++ signature: `int _0x091882DE52B6EA54(Any p0)`
#[doc(alias = "_0x091882DE52B6EA54")]
#[doc(alias = "N_0x091882DE52B6EA54")]
#[inline]
pub fn _0x091882de52b6ea54(p0: Any) -> i32 {
    invoke(0x091882DE52B6EA54, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x09AEDBC5D4EFE526` — Native ID `0x09AEDBC5D4EFE526` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x09AEDBC5D4EFE526`
/// - C++ signature: `BOOL _0x09AEDBC5D4EFE526()`
#[doc(alias = "_0x09AEDBC5D4EFE526")]
#[doc(alias = "N_0x09AEDBC5D4EFE526")]
#[inline]
pub fn _0x09aedbc5d4efe526() -> bool {
    invoke(0x09AEDBC5D4EFE526, |_| {})
}

/// `AUDIO::_0x0D4C773BA6E9C6E8` — Native ID `0x0D4C773BA6E9C6E8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0D4C773BA6E9C6E8`
/// - C++ signature: `BOOL _0x0D4C773BA6E9C6E8(int p0, Any p1)`
#[doc(alias = "_0x0D4C773BA6E9C6E8")]
#[doc(alias = "N_0x0D4C773BA6E9C6E8")]
#[inline]
pub fn _0x0d4c773ba6e9c6e8(p0: i32, p1: Any) -> bool {
    invoke(0x0D4C773BA6E9C6E8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x0E476E913B7E5DC2` — Native ID `0x0E476E913B7E5DC2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0E476E913B7E5DC2`
/// - C++ signature: `void _0x0E476E913B7E5DC2(Entity p0, Hash p1, int p2)`
#[doc(alias = "_0x0E476E913B7E5DC2")]
#[doc(alias = "N_0x0E476E913B7E5DC2")]
#[inline]
pub fn _0x0e476e913b7e5dc2(p0: Entity, p1: Hash, p2: i32) {
    invoke(0x0E476E913B7E5DC2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x0EBE4BD680AD8903` — Native ID `0x0EBE4BD680AD8903` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0EBE4BD680AD8903`
/// - C++ signature: `int _0x0EBE4BD680AD8903(Entity p0, Any p1)`
#[doc(alias = "_0x0EBE4BD680AD8903")]
#[doc(alias = "N_0x0EBE4BD680AD8903")]
#[inline]
pub fn _0x0ebe4bd680ad8903(p0: Entity, p1: Any) -> i32 {
    invoke(0x0EBE4BD680AD8903, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x114F718A70422197` — Native ID `0x114F718A70422197` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x114F718A70422197`
/// - C++ signature: `void _0x114F718A70422197(Entity p0)`
#[doc(alias = "_0x114F718A70422197")]
#[doc(alias = "N_0x114F718A70422197")]
#[inline]
pub fn _0x114f718a70422197(p0: Entity) {
    invoke(0x114F718A70422197, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x11D6D35159CBF789` — Native ID `0x11D6D35159CBF789` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x11D6D35159CBF789`
/// - C++ signature: `int _0x11D6D35159CBF789(Entity p0, Any p1)`
#[doc(alias = "_0x11D6D35159CBF789")]
#[doc(alias = "N_0x11D6D35159CBF789")]
#[inline]
pub fn _0x11d6d35159cbf789(p0: Entity, p1: Any) -> i32 {
    invoke(0x11D6D35159CBF789, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x162F83ECA6218A46` — Native ID `0x162F83ECA6218A46` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x162F83ECA6218A46`
/// - C++ signature: `int _0x162F83ECA6218A46(Entity p0, Any p1)`
#[doc(alias = "_0x162F83ECA6218A46")]
#[doc(alias = "N_0x162F83ECA6218A46")]
#[inline]
pub fn _0x162f83eca6218a46(p0: Entity, p1: Any) -> i32 {
    invoke(0x162F83ECA6218A46, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x16DB948F087643BE` — Native ID `0x16DB948F087643BE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x16DB948F087643BE`
/// - C++ signature: `int _0x16DB948F087643BE()`
#[doc(alias = "_0x16DB948F087643BE")]
#[doc(alias = "N_0x16DB948F087643BE")]
#[inline]
pub fn _0x16db948f087643be() -> i32 {
    invoke(0x16DB948F087643BE, |_| {})
}

/// `AUDIO::_0x16F651EFEC6190D0` — Native ID `0x16F651EFEC6190D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x16F651EFEC6190D0`
/// - C++ signature: `BOOL _0x16F651EFEC6190D0(int p0)`
#[doc(alias = "_0x16F651EFEC6190D0")]
#[doc(alias = "N_0x16F651EFEC6190D0")]
#[inline]
pub fn _0x16f651efec6190d0(p0: i32) -> bool {
    invoke(0x16F651EFEC6190D0, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x18FA57490F9BD54C` — Native ID `0x18FA57490F9BD54C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x18FA57490F9BD54C`
/// - C++ signature: `BOOL _0x18FA57490F9BD54C(int p0)`
#[doc(alias = "_0x18FA57490F9BD54C")]
#[doc(alias = "N_0x18FA57490F9BD54C")]
#[inline]
pub fn _0x18fa57490f9bd54c(p0: i32) -> bool {
    invoke(0x18FA57490F9BD54C, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x1D7161413525F8A0` — Native ID `0x1D7161413525F8A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1D7161413525F8A0`
/// - C++ signature: `void _0x1D7161413525F8A0(int p0, Vector3 p1)`
#[doc(alias = "_0x1D7161413525F8A0")]
#[doc(alias = "N_0x1D7161413525F8A0")]
#[inline]
pub fn _0x1d7161413525f8a0(p0: i32, p1: Vector3) {
    invoke(0x1D7161413525F8A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x1D7887320A03644B` — Native ID `0x1D7887320A03644B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x1D7887320A03644B`
/// - C++ signature: `void _0x1D7887320A03644B(int p0)`
#[doc(alias = "_0x1D7887320A03644B")]
#[doc(alias = "N_0x1D7887320A03644B")]
#[inline]
pub fn _0x1d7887320a03644b(p0: i32) {
    invoke(0x1D7887320A03644B, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x214EBCB20C3E758F` — Native ID `0x214EBCB20C3E758F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x214EBCB20C3E758F`
/// - C++ signature: `void _0x214EBCB20C3E758F(int p0)`
#[doc(alias = "_0x214EBCB20C3E758F")]
#[doc(alias = "N_0x214EBCB20C3E758F")]
#[inline]
pub fn _0x214ebcb20c3e758f(p0: i32) {
    invoke(0x214EBCB20C3E758F, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x26B0B99597630CA0` — Native ID `0x26B0B99597630CA0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x26B0B99597630CA0`
/// - C++ signature: `BOOL _0x26B0B99597630CA0(int p0, float p1)`
#[doc(alias = "_0x26B0B99597630CA0")]
#[doc(alias = "N_0x26B0B99597630CA0")]
#[inline]
pub fn _0x26b0b99597630ca0(p0: i32, p1: f32) -> bool {
    invoke(0x26B0B99597630CA0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x28BB7619BA205458` — Native ID `0x28BB7619BA205458` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x28BB7619BA205458`
/// - C++ signature: `void _0x28BB7619BA205458(int p0, int p1, float p2)`
#[doc(alias = "_0x28BB7619BA205458")]
#[doc(alias = "N_0x28BB7619BA205458")]
#[inline]
pub fn _0x28bb7619ba205458(p0: i32, p1: i32, p2: f32) {
    invoke(0x28BB7619BA205458, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x29BCE81127E769D6` — Native ID `0x29BCE81127E769D6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x29BCE81127E769D6`
/// - C++ signature: `void _0x29BCE81127E769D6(Entity p0)`
#[doc(alias = "_0x29BCE81127E769D6")]
#[doc(alias = "N_0x29BCE81127E769D6")]
#[inline]
pub fn _0x29bce81127e769d6(p0: Entity) {
    invoke(0x29BCE81127E769D6, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x2B5C25E06CA24269` — Native ID `0x2B5C25E06CA24269` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2B5C25E06CA24269`
/// - C++ signature: `int _0x2B5C25E06CA24269(int p0, int p1)`
#[doc(alias = "_0x2B5C25E06CA24269")]
#[doc(alias = "N_0x2B5C25E06CA24269")]
#[inline]
pub fn _0x2b5c25e06ca24269(p0: i32, p1: i32) -> i32 {
    invoke(0x2B5C25E06CA24269, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x2CD66CE71C0564AB` — Native ID `0x2CD66CE71C0564AB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x2CD66CE71C0564AB`
/// - C++ signature: `int _0x2CD66CE71C0564AB(int p0)`
#[doc(alias = "_0x2CD66CE71C0564AB")]
#[doc(alias = "N_0x2CD66CE71C0564AB")]
#[inline]
pub fn _0x2cd66ce71c0564ab(p0: i32) -> i32 {
    invoke(0x2CD66CE71C0564AB, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x3020D780C1CFFDD7` — Native ID `0x3020D780C1CFFDD7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3020D780C1CFFDD7`
/// - C++ signature: `BOOL _0x3020D780C1CFFDD7(Entity p0, Entity p1)`
#[doc(alias = "_0x3020D780C1CFFDD7")]
#[doc(alias = "N_0x3020D780C1CFFDD7")]
#[inline]
pub fn _0x3020d780c1cffdd7(p0: Entity, p1: Entity) -> bool {
    invoke(0x3020D780C1CFFDD7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x30378601D0006082` — Native ID `0x30378601D0006082` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x30378601D0006082`
/// - C++ signature: `BOOL _0x30378601D0006082(Entity p0, BOOL p1)`
#[doc(alias = "_0x30378601D0006082")]
#[doc(alias = "N_0x30378601D0006082")]
#[inline]
pub fn _0x30378601d0006082(p0: Entity, p1: bool) -> bool {
    invoke(0x30378601D0006082, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x313C58355FADCAEA` — Native ID `0x313C58355FADCAEA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x313C58355FADCAEA`
/// - C++ signature: `void _0x313C58355FADCAEA(int p0)`
#[doc(alias = "_0x313C58355FADCAEA")]
#[doc(alias = "N_0x313C58355FADCAEA")]
#[inline]
pub fn _0x313c58355fadcaea(p0: i32) {
    invoke(0x313C58355FADCAEA, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x3228AB1245B77A2D` — Native ID `0x3228AB1245B77A2D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3228AB1245B77A2D`
/// - C++ signature: `BOOL _0x3228AB1245B77A2D()`
#[doc(alias = "_0x3228AB1245B77A2D")]
#[doc(alias = "N_0x3228AB1245B77A2D")]
#[inline]
pub fn _0x3228ab1245b77a2d() -> bool {
    invoke(0x3228AB1245B77A2D, |_| {})
}

/// `AUDIO::_0x334FA1E99A0A0520` — Native ID `0x334FA1E99A0A0520` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x334FA1E99A0A0520`
/// - C++ signature: `BOOL _0x334FA1E99A0A0520(Entity p0, Any p1)`
#[doc(alias = "_0x334FA1E99A0A0520")]
#[doc(alias = "N_0x334FA1E99A0A0520")]
#[inline]
pub fn _0x334fa1e99a0a0520(p0: Entity, p1: Any) -> bool {
    invoke(0x334FA1E99A0A0520, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x363CA2A4A1B8B6E3` — Native ID `0x363CA2A4A1B8B6E3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x363CA2A4A1B8B6E3`
/// - C++ signature: `void _0x363CA2A4A1B8B6E3(BOOL p0)`
#[doc(alias = "_0x363CA2A4A1B8B6E3")]
#[doc(alias = "N_0x363CA2A4A1B8B6E3")]
#[inline]
pub fn _0x363ca2a4a1b8b6e3(p0: bool) {
    invoke(0x363CA2A4A1B8B6E3, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x363FB0C93D3B5E5D` — Native ID `0x363FB0C93D3B5E5D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x363FB0C93D3B5E5D`
/// - C++ signature: `int _0x363FB0C93D3B5E5D(int p0, Any p1)`
#[doc(alias = "_0x363FB0C93D3B5E5D")]
#[doc(alias = "N_0x363FB0C93D3B5E5D")]
#[inline]
pub fn _0x363fb0c93d3b5e5d(p0: i32, p1: Any) -> i32 {
    invoke(0x363FB0C93D3B5E5D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x39C7B1995522E6E6` — Native ID `0x39C7B1995522E6E6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x39C7B1995522E6E6`
/// - C++ signature: `void _0x39C7B1995522E6E6(int p0, int p1)`
#[doc(alias = "_0x39C7B1995522E6E6")]
#[doc(alias = "N_0x39C7B1995522E6E6")]
#[inline]
pub fn _0x39c7b1995522e6e6(p0: i32, p1: i32) {
    invoke(0x39C7B1995522E6E6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x39CE54E0DDC713C1` — Native ID `0x39CE54E0DDC713C1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x39CE54E0DDC713C1`
/// - C++ signature: `BOOL _0x39CE54E0DDC713C1()`
#[doc(alias = "_0x39CE54E0DDC713C1")]
#[doc(alias = "N_0x39CE54E0DDC713C1")]
#[inline]
pub fn _0x39ce54e0ddc713c1() -> bool {
    invoke(0x39CE54E0DDC713C1, |_| {})
}

/// `AUDIO::_0x3ABE57D595F9AD3F` — Native ID `0x3ABE57D595F9AD3F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3ABE57D595F9AD3F`
/// - C++ signature: `BOOL _0x3ABE57D595F9AD3F(Entity p0, float p1, BOOL p2)`
#[doc(alias = "_0x3ABE57D595F9AD3F")]
#[doc(alias = "N_0x3ABE57D595F9AD3F")]
#[inline]
pub fn _0x3abe57d595f9ad3f(p0: Entity, p1: f32, p2: bool) -> bool {
    invoke(0x3ABE57D595F9AD3F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x3E1B167E817C02B3` — Native ID `0x3E1B167E817C02B3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3E1B167E817C02B3`
/// - C++ signature: `void _0x3E1B167E817C02B3(int p0, int p1, int p2)`
#[doc(alias = "_0x3E1B167E817C02B3")]
#[doc(alias = "N_0x3E1B167E817C02B3")]
#[inline]
pub fn _0x3e1b167e817c02b3(p0: i32, p1: i32, p2: i32) {
    invoke(0x3E1B167E817C02B3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x3EFE26EE3DC28856` — Native ID `0x3EFE26EE3DC28856` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3EFE26EE3DC28856`
/// - C++ signature: `void _0x3EFE26EE3DC28856(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x3EFE26EE3DC28856")]
#[doc(alias = "N_0x3EFE26EE3DC28856")]
#[inline]
pub fn _0x3efe26ee3dc28856(p0: Entity, p1: i32, p2: bool) {
    invoke(0x3EFE26EE3DC28856, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x424921CA61574C02` — Native ID `0x424921CA61574C02` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x424921CA61574C02`
/// - C++ signature: `BOOL _0x424921CA61574C02(int p0, int p1)`
#[doc(alias = "_0x424921CA61574C02")]
#[doc(alias = "N_0x424921CA61574C02")]
#[inline]
pub fn _0x424921ca61574c02(p0: i32, p1: i32) -> bool {
    invoke(0x424921CA61574C02, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x44B99A791D87CAFE` — Native ID `0x44B99A791D87CAFE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x44B99A791D87CAFE`
/// - C++ signature: `int _0x44B99A791D87CAFE(int p0, Any p1)`
#[doc(alias = "_0x44B99A791D87CAFE")]
#[doc(alias = "N_0x44B99A791D87CAFE")]
#[inline]
pub fn _0x44b99a791d87cafe(p0: i32, p1: Any) -> i32 {
    invoke(0x44B99A791D87CAFE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x454D276746C6CF29` — Native ID `0x454D276746C6CF29` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x454D276746C6CF29`
/// - C++ signature: `BOOL _0x454D276746C6CF29(int p0)`
#[doc(alias = "_0x454D276746C6CF29")]
#[doc(alias = "N_0x454D276746C6CF29")]
#[inline]
pub fn _0x454d276746c6cf29(p0: i32) -> bool {
    invoke(0x454D276746C6CF29, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x45C3A922203A309E` — Native ID `0x45C3A922203A309E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x45C3A922203A309E`
/// - C++ signature: `BOOL _0x45C3A922203A309E(Entity p0, Entity p1, int p2)`
#[doc(alias = "_0x45C3A922203A309E")]
#[doc(alias = "N_0x45C3A922203A309E")]
#[inline]
pub fn _0x45c3a922203a309e(p0: Entity, p1: Entity, p2: i32) -> bool {
    invoke(0x45C3A922203A309E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x49243ABE3D72C715` — Native ID `0x49243ABE3D72C715` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x49243ABE3D72C715`
/// - C++ signature: `BOOL _0x49243ABE3D72C715(int p0)`
#[doc(alias = "_0x49243ABE3D72C715")]
#[doc(alias = "N_0x49243ABE3D72C715")]
#[inline]
pub fn _0x49243abe3d72c715(p0: i32) -> bool {
    invoke(0x49243ABE3D72C715, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x49A52CDA1FAD0F2E` — Native ID `0x49A52CDA1FAD0F2E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x49A52CDA1FAD0F2E`
/// - C++ signature: `BOOL _0x49A52CDA1FAD0F2E(Entity p0, int p1)`
#[doc(alias = "_0x49A52CDA1FAD0F2E")]
#[doc(alias = "N_0x49A52CDA1FAD0F2E")]
#[inline]
pub fn _0x49a52cda1fad0f2e(p0: Entity, p1: i32) -> bool {
    invoke(0x49A52CDA1FAD0F2E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x4ADBA08B32C26691` — Native ID `0x4ADBA08B32C26691` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4ADBA08B32C26691`
/// - C++ signature: `void _0x4ADBA08B32C26691(Entity p0, int p1, Entity p2)`
#[doc(alias = "_0x4ADBA08B32C26691")]
#[doc(alias = "N_0x4ADBA08B32C26691")]
#[inline]
pub fn _0x4adba08b32c26691(p0: Entity, p1: i32, p2: Entity) {
    invoke(0x4ADBA08B32C26691, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x4AE59B3EDA5FC337` — Native ID `0x4AE59B3EDA5FC337` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4AE59B3EDA5FC337`
/// - C++ signature: `void _0x4AE59B3EDA5FC337()`
#[doc(alias = "_0x4AE59B3EDA5FC337")]
#[doc(alias = "N_0x4AE59B3EDA5FC337")]
#[inline]
pub fn _0x4ae59b3eda5fc337() {
    invoke(0x4AE59B3EDA5FC337, |_| {})
}

/// `AUDIO::_0x4B41572D497CC750` — Native ID `0x4B41572D497CC750` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4B41572D497CC750`
/// - C++ signature: `int _0x4B41572D497CC750(int p0)`
#[doc(alias = "_0x4B41572D497CC750")]
#[doc(alias = "N_0x4B41572D497CC750")]
#[inline]
pub fn _0x4b41572d497cc750(p0: i32) -> i32 {
    invoke(0x4B41572D497CC750, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x4FFB01E04EA762C6` — Native ID `0x4FFB01E04EA762C6` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4FFB01E04EA762C6`
/// - C++ signature: `void _0x4FFB01E04EA762C6(int p0)`
#[doc(alias = "_0x4FFB01E04EA762C6")]
#[doc(alias = "N_0x4FFB01E04EA762C6")]
#[inline]
pub fn _0x4ffb01e04ea762c6(p0: i32) {
    invoke(0x4FFB01E04EA762C6, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x5228E1BFB8B1B049` — Native ID `0x5228E1BFB8B1B049` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5228E1BFB8B1B049`
/// - C++ signature: `void _0x5228E1BFB8B1B049(BOOL p0)`
#[doc(alias = "_0x5228E1BFB8B1B049")]
#[doc(alias = "N_0x5228E1BFB8B1B049")]
#[inline]
pub fn _0x5228e1bfb8b1b049(p0: bool) {
    invoke(0x5228E1BFB8B1B049, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x52E7C592801CC7D8` — Native ID `0x52E7C592801CC7D8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x52E7C592801CC7D8`
/// - C++ signature: `BOOL _0x52E7C592801CC7D8(BOOL p0)`
#[doc(alias = "_0x52E7C592801CC7D8")]
#[doc(alias = "N_0x52E7C592801CC7D8")]
#[inline]
pub fn _0x52e7c592801cc7d8(p0: bool) -> bool {
    invoke(0x52E7C592801CC7D8, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x53342055DCF38688` — Native ID `0x53342055DCF38688` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x53342055DCF38688`
/// - C++ signature: `BOOL _0x53342055DCF38688(BOOL p0)`
#[doc(alias = "_0x53342055DCF38688")]
#[doc(alias = "N_0x53342055DCF38688")]
#[inline]
pub fn _0x53342055dcf38688(p0: bool) -> bool {
    invoke(0x53342055DCF38688, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x536AF9217F976D97` — Native ID `0x536AF9217F976D97` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x536AF9217F976D97`
/// - C++ signature: `void _0x536AF9217F976D97(int p0)`
#[doc(alias = "_0x536AF9217F976D97")]
#[doc(alias = "N_0x536AF9217F976D97")]
#[inline]
pub fn _0x536af9217f976d97(p0: i32) {
    invoke(0x536AF9217F976D97, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x53B5B8096C181FAB` — Native ID `0x53B5B8096C181FAB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x53B5B8096C181FAB`
/// - C++ signature: `void _0x53B5B8096C181FAB(int p0)`
#[doc(alias = "_0x53B5B8096C181FAB")]
#[doc(alias = "N_0x53B5B8096C181FAB")]
#[inline]
pub fn _0x53b5b8096c181fab(p0: i32) {
    invoke(0x53B5B8096C181FAB, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x56C92433B5671DD7` — Native ID `0x56C92433B5671DD7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x56C92433B5671DD7`
/// - C++ signature: `Hash _0x56C92433B5671DD7(Entity p0)`
#[doc(alias = "_0x56C92433B5671DD7")]
#[doc(alias = "N_0x56C92433B5671DD7")]
#[inline]
pub fn _0x56c92433b5671dd7(p0: Entity) -> Hash {
    invoke(0x56C92433B5671DD7, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x572591FA22E2583C` — Native ID `0x572591FA22E2583C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x572591FA22E2583C`
/// - C++ signature: `BOOL _0x572591FA22E2583C(int p0)`
#[doc(alias = "_0x572591FA22E2583C")]
#[doc(alias = "N_0x572591FA22E2583C")]
#[inline]
pub fn _0x572591fa22e2583c(p0: i32) -> bool {
    invoke(0x572591FA22E2583C, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x5729033625EDA6F2` — Native ID `0x5729033625EDA6F2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5729033625EDA6F2`
/// - C++ signature: `BOOL _0x5729033625EDA6F2()`
#[doc(alias = "_0x5729033625EDA6F2")]
#[doc(alias = "N_0x5729033625EDA6F2")]
#[inline]
pub fn _0x5729033625eda6f2() -> bool {
    invoke(0x5729033625EDA6F2, |_| {})
}

/// `AUDIO::_0x584C4944E94361AA` — Native ID `0x584C4944E94361AA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x584C4944E94361AA`
/// - C++ signature: `BOOL _0x584C4944E94361AA(int p0, int p1)`
#[doc(alias = "_0x584C4944E94361AA")]
#[doc(alias = "N_0x584C4944E94361AA")]
#[inline]
pub fn _0x584c4944e94361aa(p0: i32, p1: i32) -> bool {
    invoke(0x584C4944E94361AA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x5856A33AB305C4EB` — Native ID `0x5856A33AB305C4EB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5856A33AB305C4EB`
/// - C++ signature: `void _0x5856A33AB305C4EB(int p0, Any p1)`
#[doc(alias = "_0x5856A33AB305C4EB")]
#[doc(alias = "N_0x5856A33AB305C4EB")]
#[inline]
pub fn _0x5856a33ab305c4eb(p0: i32, p1: Any) {
    invoke(0x5856A33AB305C4EB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x58F42912BE725C5A` — Native ID `0x58F42912BE725C5A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x58F42912BE725C5A`
/// - C++ signature: `BOOL _0x58F42912BE725C5A(Entity p0, int p1)`
#[doc(alias = "_0x58F42912BE725C5A")]
#[doc(alias = "N_0x58F42912BE725C5A")]
#[inline]
pub fn _0x58f42912be725c5a(p0: Entity, p1: i32) -> bool {
    invoke(0x58F42912BE725C5A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x5B7B50A4B51DBB0F` — Native ID `0x5B7B50A4B51DBB0F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5B7B50A4B51DBB0F`
/// - C++ signature: `void _0x5B7B50A4B51DBB0F(int p0, Entity p1)`
#[doc(alias = "_0x5B7B50A4B51DBB0F")]
#[doc(alias = "N_0x5B7B50A4B51DBB0F")]
#[inline]
pub fn _0x5b7b50a4b51dbb0f(p0: i32, p1: Entity) {
    invoke(0x5B7B50A4B51DBB0F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x5BAB380BB336F715` — Native ID `0x5BAB380BB336F715` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5BAB380BB336F715`
/// - C++ signature: `void _0x5BAB380BB336F715(int p0)`
#[doc(alias = "_0x5BAB380BB336F715")]
#[doc(alias = "N_0x5BAB380BB336F715")]
#[inline]
pub fn _0x5bab380bb336f715(p0: i32) {
    invoke(0x5BAB380BB336F715, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x5BCDDC748EB011D2` — Native ID `0x5BCDDC748EB011D2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5BCDDC748EB011D2`
/// - C++ signature: `void _0x5BCDDC748EB011D2(int p0, Vector3 p1)`
#[doc(alias = "_0x5BCDDC748EB011D2")]
#[doc(alias = "N_0x5BCDDC748EB011D2")]
#[inline]
pub fn _0x5bcddc748eb011d2(p0: i32, p1: Vector3) {
    invoke(0x5BCDDC748EB011D2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x5DCA2E8855A8FBAB` — Native ID `0x5DCA2E8855A8FBAB` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5DCA2E8855A8FBAB`
/// - C++ signature: `void _0x5DCA2E8855A8FBAB()`
#[doc(alias = "_0x5DCA2E8855A8FBAB")]
#[doc(alias = "N_0x5DCA2E8855A8FBAB")]
#[inline]
pub fn _0x5dca2e8855a8fbab() {
    invoke(0x5DCA2E8855A8FBAB, |_| {})
}

/// `AUDIO::_0x621221D12B11A7C3` — Native ID `0x621221D12B11A7C3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x621221D12B11A7C3`
/// - C++ signature: `BOOL _0x621221D12B11A7C3()`
#[doc(alias = "_0x621221D12B11A7C3")]
#[doc(alias = "N_0x621221D12B11A7C3")]
#[inline]
pub fn _0x621221d12b11a7c3() -> bool {
    invoke(0x621221D12B11A7C3, |_| {})
}

/// `AUDIO::_0x63864FBF4E83982E` — Native ID `0x63864FBF4E83982E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x63864FBF4E83982E`
/// - C++ signature: `BOOL _0x63864FBF4E83982E(Entity p0, int p1)`
#[doc(alias = "_0x63864FBF4E83982E")]
#[doc(alias = "N_0x63864FBF4E83982E")]
#[inline]
pub fn _0x63864fbf4e83982e(p0: Entity, p1: i32) -> bool {
    invoke(0x63864FBF4E83982E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x677FF584DDFB6EF5` — Native ID `0x677FF584DDFB6EF5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x677FF584DDFB6EF5`
/// - C++ signature: `void _0x677FF584DDFB6EF5(int p0, Any p1)`
#[doc(alias = "_0x677FF584DDFB6EF5")]
#[doc(alias = "N_0x677FF584DDFB6EF5")]
#[inline]
pub fn _0x677ff584ddfb6ef5(p0: i32, p1: Any) {
    invoke(0x677FF584DDFB6EF5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x67CFF02EF5DC43A0` — Native ID `0x67CFF02EF5DC43A0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x67CFF02EF5DC43A0`
/// - C++ signature: `int _0x67CFF02EF5DC43A0(int p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0x67CFF02EF5DC43A0")]
#[doc(alias = "N_0x67CFF02EF5DC43A0")]
#[inline]
pub fn _0x67cff02ef5dc43a0(p0: i32, p1: i32, p2: bool, p3: bool) -> i32 {
    invoke(0x67CFF02EF5DC43A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `AUDIO::_0x6ABE55C01B13BF23` — Native ID `0x6ABE55C01B13BF23` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6ABE55C01B13BF23`
/// - C++ signature: `void _0x6ABE55C01B13BF23(int p0, Entity p1)`
#[doc(alias = "_0x6ABE55C01B13BF23")]
#[doc(alias = "N_0x6ABE55C01B13BF23")]
#[inline]
pub fn _0x6abe55c01b13bf23(p0: i32, p1: Entity) {
    invoke(0x6ABE55C01B13BF23, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x6AF65AE9540919BE` — Native ID `0x6AF65AE9540919BE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6AF65AE9540919BE`
/// - C++ signature: `BOOL _0x6AF65AE9540919BE(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0x6AF65AE9540919BE")]
#[doc(alias = "N_0x6AF65AE9540919BE")]
#[inline]
pub fn _0x6af65ae9540919be(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0x6AF65AE9540919BE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x6BB578E4FC89D874` — Native ID `0x6BB578E4FC89D874` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6BB578E4FC89D874`
/// - C++ signature: `BOOL _0x6BB578E4FC89D874(Vector3 p0)`
#[doc(alias = "_0x6BB578E4FC89D874")]
#[doc(alias = "N_0x6BB578E4FC89D874")]
#[inline]
pub fn _0x6bb578e4fc89d874(p0: Vector3) -> bool {
    invoke(0x6BB578E4FC89D874, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x6BB86CE0A5ECA795` — Native ID `0x6BB86CE0A5ECA795` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6BB86CE0A5ECA795`
/// - C++ signature: `BOOL _0x6BB86CE0A5ECA795(BOOL p0)`
#[doc(alias = "_0x6BB86CE0A5ECA795")]
#[doc(alias = "N_0x6BB86CE0A5ECA795")]
#[inline]
pub fn _0x6bb86ce0a5eca795(p0: bool) -> bool {
    invoke(0x6BB86CE0A5ECA795, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x6D452DECAA3BF48A` — Native ID `0x6D452DECAA3BF48A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6D452DECAA3BF48A`
/// - C++ signature: `int _0x6D452DECAA3BF48A(int p0, int p1)`
#[doc(alias = "_0x6D452DECAA3BF48A")]
#[doc(alias = "N_0x6D452DECAA3BF48A")]
#[inline]
pub fn _0x6d452decaa3bf48a(p0: i32, p1: i32) -> i32 {
    invoke(0x6D452DECAA3BF48A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x6DFA31CE5F28660F` — Native ID `0x6DFA31CE5F28660F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6DFA31CE5F28660F`
/// - C++ signature: `void _0x6DFA31CE5F28660F(int p0, int p1, float p2)`
#[doc(alias = "_0x6DFA31CE5F28660F")]
#[doc(alias = "N_0x6DFA31CE5F28660F")]
#[inline]
pub fn _0x6dfa31ce5f28660f(p0: i32, p1: i32, p2: f32) {
    invoke(0x6DFA31CE5F28660F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x6E60C14FB1196778` — Native ID `0x6E60C14FB1196778` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6E60C14FB1196778`
/// - C++ signature: `Any _0x6E60C14FB1196778(int p0, Any p1, int p2, BOOL p3, BOOL p4)`
#[doc(alias = "_0x6E60C14FB1196778")]
#[doc(alias = "N_0x6E60C14FB1196778")]
#[inline]
pub fn _0x6e60c14fb1196778(p0: i32, p1: Any, p2: i32, p3: bool, p4: bool) -> Any {
    invoke(0x6E60C14FB1196778, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `AUDIO::_0x6ECB2086C9366752` — Native ID `0x6ECB2086C9366752` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6ECB2086C9366752`
/// - C++ signature: `void _0x6ECB2086C9366752()`
#[doc(alias = "_0x6ECB2086C9366752")]
#[doc(alias = "N_0x6ECB2086C9366752")]
#[inline]
pub fn _0x6ecb2086c9366752() {
    invoke(0x6ECB2086C9366752, |_| {})
}

/// `AUDIO::_0x6EDC1C472F721353` — Native ID `0x6EDC1C472F721353` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6EDC1C472F721353`
/// - C++ signature: `void _0x6EDC1C472F721353(int p0)`
#[doc(alias = "_0x6EDC1C472F721353")]
#[doc(alias = "N_0x6EDC1C472F721353")]
#[inline]
pub fn _0x6edc1c472f721353(p0: i32) {
    invoke(0x6EDC1C472F721353, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x74C4241B2912BA19` — Native ID `0x74C4241B2912BA19` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x74C4241B2912BA19`
/// - C++ signature: `BOOL _0x74C4241B2912BA19(Entity p0, int p1)`
#[doc(alias = "_0x74C4241B2912BA19")]
#[doc(alias = "N_0x74C4241B2912BA19")]
#[inline]
pub fn _0x74c4241b2912ba19(p0: Entity, p1: i32) -> bool {
    invoke(0x74C4241B2912BA19, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x752A35F2866CD4A8` — Native ID `0x752A35F2866CD4A8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x752A35F2866CD4A8`
/// - C++ signature: `BOOL _0x752A35F2866CD4A8(Entity p0, Any p1)`
#[doc(alias = "_0x752A35F2866CD4A8")]
#[doc(alias = "N_0x752A35F2866CD4A8")]
#[inline]
pub fn _0x752a35f2866cd4a8(p0: Entity, p1: Any) -> bool {
    invoke(0x752A35F2866CD4A8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x753E0E179AB2FF0F` — Native ID `0x753E0E179AB2FF0F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x753E0E179AB2FF0F`
/// - C++ signature: `void _0x753E0E179AB2FF0F(int p0, int p1)`
#[doc(alias = "_0x753E0E179AB2FF0F")]
#[doc(alias = "N_0x753E0E179AB2FF0F")]
#[inline]
pub fn _0x753e0e179ab2ff0f(p0: i32, p1: i32) {
    invoke(0x753E0E179AB2FF0F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x75974C32670BA685` — Native ID `0x75974C32670BA685` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x75974C32670BA685`
/// - C++ signature: `int _0x75974C32670BA685(int p0, BOOL p1)`
#[doc(alias = "_0x75974C32670BA685")]
#[doc(alias = "N_0x75974C32670BA685")]
#[inline]
pub fn _0x75974c32670ba685(p0: i32, p1: bool) -> i32 {
    invoke(0x75974C32670BA685, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x76135DBC8D4B5FD5` — Native ID `0x76135DBC8D4B5FD5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x76135DBC8D4B5FD5`
/// - C++ signature: `void _0x76135DBC8D4B5FD5(int p0, Entity p1)`
#[doc(alias = "_0x76135DBC8D4B5FD5")]
#[doc(alias = "N_0x76135DBC8D4B5FD5")]
#[inline]
pub fn _0x76135dbc8d4b5fd5(p0: i32, p1: Entity) {
    invoke(0x76135DBC8D4B5FD5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x783FA32D64D39358` — Native ID `0x783FA32D64D39358` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x783FA32D64D39358`
/// - C++ signature: `void _0x783FA32D64D39358()`
#[doc(alias = "_0x783FA32D64D39358")]
#[doc(alias = "N_0x783FA32D64D39358")]
#[inline]
pub fn _0x783fa32d64d39358() {
    invoke(0x783FA32D64D39358, |_| {})
}

/// `AUDIO::_0x79D1FF578D38C62B` — Native ID `0x79D1FF578D38C62B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x79D1FF578D38C62B`
/// - C++ signature: `void _0x79D1FF578D38C62B(int p0, Entity p1)`
#[doc(alias = "_0x79D1FF578D38C62B")]
#[doc(alias = "N_0x79D1FF578D38C62B")]
#[inline]
pub fn _0x79d1ff578d38c62b(p0: i32, p1: Entity) {
    invoke(0x79D1FF578D38C62B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x7D02B81E75B54F63` — Native ID `0x7D02B81E75B54F63` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x7D02B81E75B54F63`
/// - C++ signature: `void _0x7D02B81E75B54F63(int p0)`
#[doc(alias = "_0x7D02B81E75B54F63")]
#[doc(alias = "N_0x7D02B81E75B54F63")]
#[inline]
pub fn _0x7d02b81e75b54f63(p0: i32) {
    invoke(0x7D02B81E75B54F63, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x812D762A67DFAAF8` — Native ID `0x812D762A67DFAAF8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x812D762A67DFAAF8`
/// - C++ signature: `void _0x812D762A67DFAAF8(int p0)`
#[doc(alias = "_0x812D762A67DFAAF8")]
#[doc(alias = "N_0x812D762A67DFAAF8")]
#[inline]
pub fn _0x812d762a67dfaaf8(p0: i32) {
    invoke(0x812D762A67DFAAF8, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x89839F28C39A7645` — Native ID `0x89839F28C39A7645` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x89839F28C39A7645`
/// - C++ signature: `BOOL _0x89839F28C39A7645()`
#[doc(alias = "_0x89839F28C39A7645")]
#[doc(alias = "N_0x89839F28C39A7645")]
#[inline]
pub fn _0x89839f28c39a7645() -> bool {
    invoke(0x89839F28C39A7645, |_| {})
}

/// `AUDIO::_0x89AAC13D88289B4E` — Native ID `0x89AAC13D88289B4E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x89AAC13D88289B4E`
/// - C++ signature: `BOOL _0x89AAC13D88289B4E(int p0)`
#[doc(alias = "_0x89AAC13D88289B4E")]
#[doc(alias = "N_0x89AAC13D88289B4E")]
#[inline]
pub fn _0x89aac13d88289b4e(p0: i32) -> bool {
    invoke(0x89AAC13D88289B4E, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x89D2DB8B713E6164` — Native ID `0x89D2DB8B713E6164` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x89D2DB8B713E6164`
/// - C++ signature: `int _0x89D2DB8B713E6164(int p0, int p1)`
#[doc(alias = "_0x89D2DB8B713E6164")]
#[doc(alias = "N_0x89D2DB8B713E6164")]
#[inline]
pub fn _0x89d2db8b713e6164(p0: i32, p1: i32) -> i32 {
    invoke(0x89D2DB8B713E6164, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x8B8397A4EF56FD70` — Native ID `0x8B8397A4EF56FD70` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8B8397A4EF56FD70`
/// - C++ signature: `Hash _0x8B8397A4EF56FD70(int p0)`
#[doc(alias = "_0x8B8397A4EF56FD70")]
#[doc(alias = "N_0x8B8397A4EF56FD70")]
#[inline]
pub fn _0x8b8397a4ef56fd70(p0: i32) -> Hash {
    invoke(0x8B8397A4EF56FD70, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x8CA0A2F245D5AFB7` — Native ID `0x8CA0A2F245D5AFB7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8CA0A2F245D5AFB7`
/// - C++ signature: `BOOL _0x8CA0A2F245D5AFB7(int p0, int p1)`
#[doc(alias = "_0x8CA0A2F245D5AFB7")]
#[doc(alias = "N_0x8CA0A2F245D5AFB7")]
#[inline]
pub fn _0x8ca0a2f245d5afb7(p0: i32, p1: i32) -> bool {
    invoke(0x8CA0A2F245D5AFB7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x8CEF1452C8BFAFA2` — Native ID `0x8CEF1452C8BFAFA2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8CEF1452C8BFAFA2`
/// - C++ signature: `void _0x8CEF1452C8BFAFA2(int p0)`
#[doc(alias = "_0x8CEF1452C8BFAFA2")]
#[doc(alias = "N_0x8CEF1452C8BFAFA2")]
#[inline]
pub fn _0x8cef1452c8bfafa2(p0: i32) {
    invoke(0x8CEF1452C8BFAFA2, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x8E9AFE80626AEE27` — Native ID `0x8E9AFE80626AEE27` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8E9AFE80626AEE27`
/// - C++ signature: `BOOL _0x8E9AFE80626AEE27(Entity p0, Hash p1, Entity p2, int p3, int p4, int p5)`
#[doc(alias = "_0x8E9AFE80626AEE27")]
#[doc(alias = "N_0x8E9AFE80626AEE27")]
#[inline]
pub fn _0x8e9afe80626aee27(p0: Entity, p1: Hash, p2: Entity, p3: i32, p4: i32, p5: i32) -> bool {
    invoke(0x8E9AFE80626AEE27, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `AUDIO::_0x8EC3AB43B3C128B2` — Native ID `0x8EC3AB43B3C128B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8EC3AB43B3C128B2`
/// - C++ signature: `void _0x8EC3AB43B3C128B2(int p0, Any p1)`
#[doc(alias = "_0x8EC3AB43B3C128B2")]
#[doc(alias = "N_0x8EC3AB43B3C128B2")]
#[inline]
pub fn _0x8ec3ab43b3c128b2(p0: i32, p1: Any) {
    invoke(0x8EC3AB43B3C128B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0x900CAA52D9109732` — Native ID `0x900CAA52D9109732` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x900CAA52D9109732`
/// - C++ signature: `BOOL _0x900CAA52D9109732(int p0)`
#[doc(alias = "_0x900CAA52D9109732")]
#[doc(alias = "N_0x900CAA52D9109732")]
#[inline]
pub fn _0x900caa52d9109732(p0: i32) -> bool {
    invoke(0x900CAA52D9109732, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x9204CFC4E4C4BC4B` — Native ID `0x9204CFC4E4C4BC4B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9204CFC4E4C4BC4B`
/// - C++ signature: `BOOL _0x9204CFC4E4C4BC4B(Any p0)`
#[doc(alias = "_0x9204CFC4E4C4BC4B")]
#[doc(alias = "N_0x9204CFC4E4C4BC4B")]
#[inline]
pub fn _0x9204cfc4e4c4bc4b(p0: Any) -> bool {
    invoke(0x9204CFC4E4C4BC4B, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x920E2B0799F57078` — Native ID `0x920E2B0799F57078` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x920E2B0799F57078`
/// - C++ signature: `void _0x920E2B0799F57078(int p0)`
#[doc(alias = "_0x920E2B0799F57078")]
#[doc(alias = "N_0x920E2B0799F57078")]
#[inline]
pub fn _0x920e2b0799f57078(p0: i32) {
    invoke(0x920E2B0799F57078, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x9272C400555EBD7D` — Native ID `0x9272C400555EBD7D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9272C400555EBD7D`
/// - C++ signature: `Entity _0x9272C400555EBD7D(Entity p0)`
#[doc(alias = "_0x9272C400555EBD7D")]
#[doc(alias = "N_0x9272C400555EBD7D")]
#[inline]
pub fn _0x9272c400555ebd7d(p0: Entity) -> Entity {
    invoke(0x9272C400555EBD7D, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x94CF96E6CE45C1FD` — Native ID `0x94CF96E6CE45C1FD` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x94CF96E6CE45C1FD`
/// - C++ signature: `int _0x94CF96E6CE45C1FD()`
#[doc(alias = "_0x94CF96E6CE45C1FD")]
#[doc(alias = "N_0x94CF96E6CE45C1FD")]
#[inline]
pub fn _0x94cf96e6ce45c1fd() -> i32 {
    invoke(0x94CF96E6CE45C1FD, |_| {})
}

/// `AUDIO::_0x9A1EC039FD93F37D` — Native ID `0x9A1EC039FD93F37D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9A1EC039FD93F37D`
/// - C++ signature: `int _0x9A1EC039FD93F37D(int p0, int p1, BOOL p2)`
#[doc(alias = "_0x9A1EC039FD93F37D")]
#[doc(alias = "N_0x9A1EC039FD93F37D")]
#[inline]
pub fn _0x9a1ec039fd93f37d(p0: i32, p1: i32, p2: bool) -> i32 {
    invoke(0x9A1EC039FD93F37D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0x9AAB62BB8D2F5ADE` — Native ID `0x9AAB62BB8D2F5ADE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9AAB62BB8D2F5ADE`
/// - C++ signature: `void _0x9AAB62BB8D2F5ADE(int p0)`
#[doc(alias = "_0x9AAB62BB8D2F5ADE")]
#[doc(alias = "N_0x9AAB62BB8D2F5ADE")]
#[inline]
pub fn _0x9aab62bb8d2f5ade(p0: i32) {
    invoke(0x9AAB62BB8D2F5ADE, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x9D27516D9F8BE4F7` — Native ID `0x9D27516D9F8BE4F7` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9D27516D9F8BE4F7`
/// - C++ signature: `BOOL _0x9D27516D9F8BE4F7(Any p0)`
#[doc(alias = "_0x9D27516D9F8BE4F7")]
#[doc(alias = "N_0x9D27516D9F8BE4F7")]
#[inline]
pub fn _0x9d27516d9f8be4f7(p0: Any) -> bool {
    invoke(0x9D27516D9F8BE4F7, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0x9E922CE01563A2C8` — Native ID `0x9E922CE01563A2C8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x9E922CE01563A2C8`
/// - C++ signature: `Entity _0x9E922CE01563A2C8()`
#[doc(alias = "_0x9E922CE01563A2C8")]
#[doc(alias = "N_0x9E922CE01563A2C8")]
#[inline]
pub fn _0x9e922ce01563a2c8() -> Entity {
    invoke(0x9E922CE01563A2C8, |_| {})
}

/// `AUDIO::_0xA029C510F280295A` — Native ID `0xA029C510F280295A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA029C510F280295A`
/// - C++ signature: `void _0xA029C510F280295A(int p0, int p1, BOOL p2)`
#[doc(alias = "_0xA029C510F280295A")]
#[doc(alias = "N_0xA029C510F280295A")]
#[inline]
pub fn _0xa029c510f280295a(p0: i32, p1: i32, p2: bool) {
    invoke(0xA029C510F280295A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xA284EF8E7B88B751` — Native ID `0xA284EF8E7B88B751` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA284EF8E7B88B751`
/// - C++ signature: `BOOL _0xA284EF8E7B88B751(BOOL p0)`
#[doc(alias = "_0xA284EF8E7B88B751")]
#[doc(alias = "N_0xA284EF8E7B88B751")]
#[inline]
pub fn _0xa284ef8e7b88b751(p0: bool) -> bool {
    invoke(0xA284EF8E7B88B751, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xA620727E5E485B16` — Native ID `0xA620727E5E485B16` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA620727E5E485B16`
/// - C++ signature: `void _0xA620727E5E485B16(int p0)`
#[doc(alias = "_0xA620727E5E485B16")]
#[doc(alias = "N_0xA620727E5E485B16")]
#[inline]
pub fn _0xa620727e5e485b16(p0: i32) {
    invoke(0xA620727E5E485B16, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xA8423A60990371F0` — Native ID `0xA8423A60990371F0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA8423A60990371F0`
/// - C++ signature: `void _0xA8423A60990371F0(int p0)`
#[doc(alias = "_0xA8423A60990371F0")]
#[doc(alias = "N_0xA8423A60990371F0")]
#[inline]
pub fn _0xa8423a60990371f0(p0: i32) {
    invoke(0xA8423A60990371F0, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xAC83B9026F5A7956` — Native ID `0xAC83B9026F5A7956` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAC83B9026F5A7956`
/// - C++ signature: `void _0xAC83B9026F5A7956(int p0)`
#[doc(alias = "_0xAC83B9026F5A7956")]
#[doc(alias = "N_0xAC83B9026F5A7956")]
#[inline]
pub fn _0xac83b9026f5a7956(p0: i32) {
    invoke(0xAC83B9026F5A7956, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xB05553D0CDF5D425` — Native ID `0xB05553D0CDF5D425` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB05553D0CDF5D425`
/// - C++ signature: `void _0xB05553D0CDF5D425(int p0, Vector3 p1)`
#[doc(alias = "_0xB05553D0CDF5D425")]
#[doc(alias = "N_0xB05553D0CDF5D425")]
#[inline]
pub fn _0xb05553d0cdf5d425(p0: i32, p1: Vector3) {
    invoke(0xB05553D0CDF5D425, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xB233F62AD14982A9` — Native ID `0xB233F62AD14982A9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB233F62AD14982A9`
/// - C++ signature: `void _0xB233F62AD14982A9(int p0)`
#[doc(alias = "_0xB233F62AD14982A9")]
#[doc(alias = "N_0xB233F62AD14982A9")]
#[inline]
pub fn _0xb233f62ad14982a9(p0: i32) {
    invoke(0xB233F62AD14982A9, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xB48309D0B2155BB0` — Native ID `0xB48309D0B2155BB0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB48309D0B2155BB0`
/// - C++ signature: `void _0xB48309D0B2155BB0(int p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xB48309D0B2155BB0")]
#[doc(alias = "N_0xB48309D0B2155BB0")]
#[inline]
pub fn _0xb48309d0b2155bb0(p0: i32, p1: i32, p2: bool, p3: bool) {
    invoke(0xB48309D0B2155BB0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `AUDIO::_0xBB4785FF35F169D8` — Native ID `0xBB4785FF35F169D8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBB4785FF35F169D8`
/// - C++ signature: `BOOL _0xBB4785FF35F169D8(Entity p0, int p1, BOOL p2, BOOL p3)`
#[doc(alias = "_0xBB4785FF35F169D8")]
#[doc(alias = "N_0xBB4785FF35F169D8")]
#[inline]
pub fn _0xbb4785ff35f169d8(p0: Entity, p1: i32, p2: bool, p3: bool) -> bool {
    invoke(0xBB4785FF35F169D8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `AUDIO::_0xBB80969118514B90` — Native ID `0xBB80969118514B90` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBB80969118514B90`
/// - C++ signature: `void _0xBB80969118514B90(Entity p0, BOOL p1)`
#[doc(alias = "_0xBB80969118514B90")]
#[doc(alias = "N_0xBB80969118514B90")]
#[inline]
pub fn _0xbb80969118514b90(p0: Entity, p1: bool) {
    invoke(0xBB80969118514B90, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xBC148C5D06C16D55` — Native ID `0xBC148C5D06C16D55` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBC148C5D06C16D55`
/// - C++ signature: `void _0xBC148C5D06C16D55(int p0, int p1, int p2)`
#[doc(alias = "_0xBC148C5D06C16D55")]
#[doc(alias = "N_0xBC148C5D06C16D55")]
#[inline]
pub fn _0xbc148c5d06c16d55(p0: i32, p1: i32, p2: i32) {
    invoke(0xBC148C5D06C16D55, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xBD6EFF58FEBCBE8E` — Native ID `0xBD6EFF58FEBCBE8E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBD6EFF58FEBCBE8E`
/// - C++ signature: `void _0xBD6EFF58FEBCBE8E(Entity p0, int p1)`
#[doc(alias = "_0xBD6EFF58FEBCBE8E")]
#[doc(alias = "N_0xBD6EFF58FEBCBE8E")]
#[inline]
pub fn _0xbd6eff58febcbe8e(p0: Entity, p1: i32) {
    invoke(0xBD6EFF58FEBCBE8E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xBE5C23272279A9D1` — Native ID `0xBE5C23272279A9D1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBE5C23272279A9D1`
/// - C++ signature: `BOOL _0xBE5C23272279A9D1(int p0)`
#[doc(alias = "_0xBE5C23272279A9D1")]
#[doc(alias = "N_0xBE5C23272279A9D1")]
#[inline]
pub fn _0xbe5c23272279a9d1(p0: i32) -> bool {
    invoke(0xBE5C23272279A9D1, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xBE7D321792EBCE8B` — Native ID `0xBE7D321792EBCE8B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBE7D321792EBCE8B`
/// - C++ signature: `void _0xBE7D321792EBCE8B(int p0)`
#[doc(alias = "_0xBE7D321792EBCE8B")]
#[doc(alias = "N_0xBE7D321792EBCE8B")]
#[inline]
pub fn _0xbe7d321792ebce8b(p0: i32) {
    invoke(0xBE7D321792EBCE8B, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xBEFA10375C914966` — Native ID `0xBEFA10375C914966` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBEFA10375C914966`
/// - C++ signature: `BOOL _0xBEFA10375C914966(Entity p0)`
#[doc(alias = "_0xBEFA10375C914966")]
#[doc(alias = "N_0xBEFA10375C914966")]
#[inline]
pub fn _0xbefa10375c914966(p0: Entity) -> bool {
    invoke(0xBEFA10375C914966, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xBF04DDD5E14CFA08` — Native ID `0xBF04DDD5E14CFA08` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF04DDD5E14CFA08`
/// - C++ signature: `BOOL _0xBF04DDD5E14CFA08(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_0xBF04DDD5E14CFA08")]
#[doc(alias = "N_0xBF04DDD5E14CFA08")]
#[inline]
pub fn _0xbf04ddd5e14cfa08(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0xBF04DDD5E14CFA08, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xBF1F301F1932F48A` — Native ID `0xBF1F301F1932F48A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF1F301F1932F48A`
/// - C++ signature: `void _0xBF1F301F1932F48A(int p0, int p1)`
#[doc(alias = "_0xBF1F301F1932F48A")]
#[doc(alias = "N_0xBF1F301F1932F48A")]
#[inline]
pub fn _0xbf1f301f1932f48a(p0: i32, p1: i32) {
    invoke(0xBF1F301F1932F48A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xBF3948AADF480964` — Native ID `0xBF3948AADF480964` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBF3948AADF480964`
/// - C++ signature: `BOOL _0xBF3948AADF480964(int p0)`
#[doc(alias = "_0xBF3948AADF480964")]
#[doc(alias = "N_0xBF3948AADF480964")]
#[inline]
pub fn _0xbf3948aadf480964(p0: i32) -> bool {
    invoke(0xBF3948AADF480964, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xC4758A2FB7A7EB71` — Native ID `0xC4758A2FB7A7EB71` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC4758A2FB7A7EB71`
/// - C++ signature: `void _0xC4758A2FB7A7EB71()`
#[doc(alias = "_0xC4758A2FB7A7EB71")]
#[doc(alias = "N_0xC4758A2FB7A7EB71")]
#[inline]
pub fn _0xc4758a2fb7a7eb71() {
    invoke(0xC4758A2FB7A7EB71, |_| {})
}

/// `AUDIO::_0xC66E5C39D8F38065` — Native ID `0xC66E5C39D8F38065` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC66E5C39D8F38065`
/// - C++ signature: `Any _0xC66E5C39D8F38065(Entity p0, int p1, int p2, BOOL p3, BOOL p4, BOOL p5, Any p6, int p7)`
#[doc(alias = "_0xC66E5C39D8F38065")]
#[doc(alias = "N_0xC66E5C39D8F38065")]
#[inline]
pub fn _0xc66e5c39d8f38065(p0: Entity, p1: i32, p2: i32, p3: bool, p4: bool, p5: bool, p6: Any, p7: i32) -> Any {
    invoke(0xC66E5C39D8F38065, |args| {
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

/// `AUDIO::_0xC76DC72F6AB0DF3F` — Native ID `0xC76DC72F6AB0DF3F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC76DC72F6AB0DF3F`
/// - C++ signature: `void _0xC76DC72F6AB0DF3F(int p0, int p1, int p2)`
#[doc(alias = "_0xC76DC72F6AB0DF3F")]
#[doc(alias = "N_0xC76DC72F6AB0DF3F")]
#[inline]
pub fn _0xc76dc72f6ab0df3f(p0: i32, p1: i32, p2: i32) {
    invoke(0xC76DC72F6AB0DF3F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xC8579021B51E200C` — Native ID `0xC8579021B51E200C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xC8579021B51E200C`
/// - C++ signature: `BOOL _0xC8579021B51E200C(int p0, int p1)`
#[doc(alias = "_0xC8579021B51E200C")]
#[doc(alias = "N_0xC8579021B51E200C")]
#[inline]
pub fn _0xc8579021b51e200c(p0: i32, p1: i32) -> bool {
    invoke(0xC8579021B51E200C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xCC76678D9B79D22D` — Native ID `0xCC76678D9B79D22D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCC76678D9B79D22D`
/// - C++ signature: `BOOL _0xCC76678D9B79D22D(int p0)`
#[doc(alias = "_0xCC76678D9B79D22D")]
#[doc(alias = "N_0xCC76678D9B79D22D")]
#[inline]
pub fn _0xcc76678d9b79d22d(p0: i32) -> bool {
    invoke(0xCC76678D9B79D22D, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xCF10B9349B27F688` — Native ID `0xCF10B9349B27F688` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCF10B9349B27F688`
/// - C++ signature: `void _0xCF10B9349B27F688(int p0, Entity p1)`
#[doc(alias = "_0xCF10B9349B27F688")]
#[doc(alias = "N_0xCF10B9349B27F688")]
#[inline]
pub fn _0xcf10b9349b27f688(p0: i32, p1: Entity) {
    invoke(0xCF10B9349B27F688, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xD081442414BA38CE` — Native ID `0xD081442414BA38CE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD081442414BA38CE`
/// - C++ signature: `BOOL _0xD081442414BA38CE(int p0, Any p1)`
#[doc(alias = "_0xD081442414BA38CE")]
#[doc(alias = "N_0xD081442414BA38CE")]
#[inline]
pub fn _0xd081442414ba38ce(p0: i32, p1: Any) -> bool {
    invoke(0xD081442414BA38CE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xD248BA70D9C37382` — Native ID `0xD248BA70D9C37382` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD248BA70D9C37382`
/// - C++ signature: `void _0xD248BA70D9C37382(int p0)`
#[doc(alias = "_0xD248BA70D9C37382")]
#[doc(alias = "N_0xD248BA70D9C37382")]
#[inline]
pub fn _0xd248ba70d9c37382(p0: i32) {
    invoke(0xD248BA70D9C37382, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xD3DCFAF693C353C9` — Native ID `0xD3DCFAF693C353C9` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD3DCFAF693C353C9`
/// - C++ signature: `void _0xD3DCFAF693C353C9(Any p0, int p1)`
#[doc(alias = "_0xD3DCFAF693C353C9")]
#[doc(alias = "N_0xD3DCFAF693C353C9")]
#[inline]
pub fn _0xd3dcfaf693c353c9(p0: Any, p1: i32) {
    invoke(0xD3DCFAF693C353C9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xD7E6EB2F7F2ABEB3` — Native ID `0xD7E6EB2F7F2ABEB3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD7E6EB2F7F2ABEB3`
/// - C++ signature: `void _0xD7E6EB2F7F2ABEB3(Entity p0, BOOL p1)`
#[doc(alias = "_0xD7E6EB2F7F2ABEB3")]
#[doc(alias = "N_0xD7E6EB2F7F2ABEB3")]
#[inline]
pub fn _0xd7e6eb2f7f2abeb3(p0: Entity, p1: bool) {
    invoke(0xD7E6EB2F7F2ABEB3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xD98399CEB2DD4D4B` — Native ID `0xD98399CEB2DD4D4B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD98399CEB2DD4D4B`
/// - C++ signature: `BOOL _0xD98399CEB2DD4D4B(int p0, int p1)`
#[doc(alias = "_0xD98399CEB2DD4D4B")]
#[doc(alias = "N_0xD98399CEB2DD4D4B")]
#[inline]
pub fn _0xd98399ceb2dd4d4b(p0: i32, p1: i32) -> bool {
    invoke(0xD98399CEB2DD4D4B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xD9C01B4B8F539DCA` — Native ID `0xD9C01B4B8F539DCA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD9C01B4B8F539DCA`
/// - C++ signature: `BOOL _0xD9C01B4B8F539DCA(Entity p0, Vector3 p1, int p2, int p3)`
#[doc(alias = "_0xD9C01B4B8F539DCA")]
#[doc(alias = "N_0xD9C01B4B8F539DCA")]
#[inline]
pub fn _0xd9c01b4b8f539dca(p0: Entity, p1: Vector3, p2: i32, p3: i32) -> bool {
    invoke(0xD9C01B4B8F539DCA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `AUDIO::_0xDD2C81B69A33AB27` — Native ID `0xDD2C81B69A33AB27` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDD2C81B69A33AB27`
/// - C++ signature: `BOOL _0xDD2C81B69A33AB27(int p0)`
#[doc(alias = "_0xDD2C81B69A33AB27")]
#[doc(alias = "N_0xDD2C81B69A33AB27")]
#[inline]
pub fn _0xdd2c81b69a33ab27(p0: i32) -> bool {
    invoke(0xDD2C81B69A33AB27, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xDD9CFCED8AC3AD81` — Native ID `0xDD9CFCED8AC3AD81` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xDD9CFCED8AC3AD81`
/// - C++ signature: `void _0xDD9CFCED8AC3AD81(int p0)`
#[doc(alias = "_0xDD9CFCED8AC3AD81")]
#[doc(alias = "N_0xDD9CFCED8AC3AD81")]
#[inline]
pub fn _0xdd9cfced8ac3ad81(p0: i32) {
    invoke(0xDD9CFCED8AC3AD81, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xE70B727DD6A7A614` — Native ID `0xE70B727DD6A7A614` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE70B727DD6A7A614`
/// - C++ signature: `int _0xE70B727DD6A7A614(int p0)`
#[doc(alias = "_0xE70B727DD6A7A614")]
#[doc(alias = "N_0xE70B727DD6A7A614")]
#[inline]
pub fn _0xe70b727dd6a7a614(p0: i32) -> i32 {
    invoke(0xE70B727DD6A7A614, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xE7DBA8155338C1E0` — Native ID `0xE7DBA8155338C1E0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE7DBA8155338C1E0`
/// - C++ signature: `void _0xE7DBA8155338C1E0()`
#[doc(alias = "_0xE7DBA8155338C1E0")]
#[doc(alias = "N_0xE7DBA8155338C1E0")]
#[inline]
pub fn _0xe7dba8155338c1e0() {
    invoke(0xE7DBA8155338C1E0, |_| {})
}

/// `AUDIO::_0xE97A422A2EF46064` — Native ID `0xE97A422A2EF46064` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE97A422A2EF46064`
/// - C++ signature: `BOOL _0xE97A422A2EF46064(Hash p0, Entity p1)`
#[doc(alias = "_0xE97A422A2EF46064")]
#[doc(alias = "N_0xE97A422A2EF46064")]
#[inline]
pub fn _0xe97a422a2ef46064(p0: Hash, p1: Entity) -> bool {
    invoke(0xE97A422A2EF46064, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xE986E78B94B9F40F` — Native ID `0xE986E78B94B9F40F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE986E78B94B9F40F`
/// - C++ signature: `BOOL _0xE986E78B94B9F40F(Entity p0)`
#[doc(alias = "_0xE986E78B94B9F40F")]
#[doc(alias = "N_0xE986E78B94B9F40F")]
#[inline]
pub fn _0xe986e78b94b9f40f(p0: Entity) -> bool {
    invoke(0xE986E78B94B9F40F, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xEA1371159A8FA03D` — Native ID `0xEA1371159A8FA03D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA1371159A8FA03D`
/// - C++ signature: `void _0xEA1371159A8FA03D(int p0)`
#[doc(alias = "_0xEA1371159A8FA03D")]
#[doc(alias = "N_0xEA1371159A8FA03D")]
#[inline]
pub fn _0xea1371159a8fa03d(p0: i32) {
    invoke(0xEA1371159A8FA03D, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xEA8BDD2E7DA931BA` — Native ID `0xEA8BDD2E7DA931BA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEA8BDD2E7DA931BA`
/// - C++ signature: `int _0xEA8BDD2E7DA931BA(int p0, int p1, Any p2)`
#[doc(alias = "_0xEA8BDD2E7DA931BA")]
#[doc(alias = "N_0xEA8BDD2E7DA931BA")]
#[inline]
pub fn _0xea8bdd2e7da931ba(p0: i32, p1: i32, p2: Any) -> i32 {
    invoke(0xEA8BDD2E7DA931BA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xEB9443B72FDDEC28` — Native ID `0xEB9443B72FDDEC28` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEB9443B72FDDEC28`
/// - C++ signature: `void _0xEB9443B72FDDEC28(Any p0, BOOL p1)`
#[doc(alias = "_0xEB9443B72FDDEC28")]
#[doc(alias = "N_0xEB9443B72FDDEC28")]
#[inline]
pub fn _0xeb9443b72fddec28(p0: Any, p1: bool) {
    invoke(0xEB9443B72FDDEC28, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xEBD41FA0EF27A74F` — Native ID `0xEBD41FA0EF27A74F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEBD41FA0EF27A74F`
/// - C++ signature: `void _0xEBD41FA0EF27A74F(int p0, int p1, int p2)`
#[doc(alias = "_0xEBD41FA0EF27A74F")]
#[doc(alias = "N_0xEBD41FA0EF27A74F")]
#[inline]
pub fn _0xebd41fa0ef27a74f(p0: i32, p1: i32, p2: i32) {
    invoke(0xEBD41FA0EF27A74F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xEC81D1643DB667B2` — Native ID `0xEC81D1643DB667B2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEC81D1643DB667B2`
/// - C++ signature: `void _0xEC81D1643DB667B2(int p0, Vector3 p1)`
#[doc(alias = "_0xEC81D1643DB667B2")]
#[doc(alias = "N_0xEC81D1643DB667B2")]
#[inline]
pub fn _0xec81d1643db667b2(p0: i32, p1: Vector3) {
    invoke(0xEC81D1643DB667B2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xEC9C32E731043EA8` — Native ID `0xEC9C32E731043EA8` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEC9C32E731043EA8`
/// - C++ signature: `void _0xEC9C32E731043EA8(Entity p0, Any p1, int p2)`
#[doc(alias = "_0xEC9C32E731043EA8")]
#[doc(alias = "N_0xEC9C32E731043EA8")]
#[inline]
pub fn _0xec9c32e731043ea8(p0: Entity, p1: Any, p2: i32) {
    invoke(0xEC9C32E731043EA8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xECE8CF69D3B02227` — Native ID `0xECE8CF69D3B02227` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xECE8CF69D3B02227`
/// - C++ signature: `void _0xECE8CF69D3B02227()`
#[doc(alias = "_0xECE8CF69D3B02227")]
#[doc(alias = "N_0xECE8CF69D3B02227")]
#[inline]
pub fn _0xece8cf69d3b02227() {
    invoke(0xECE8CF69D3B02227, |_| {})
}

/// `AUDIO::_0xED6B56790E9B61F3` — Native ID `0xED6B56790E9B61F3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xED6B56790E9B61F3`
/// - C++ signature: `void _0xED6B56790E9B61F3(int p0, int p1, int p2)`
#[doc(alias = "_0xED6B56790E9B61F3")]
#[doc(alias = "N_0xED6B56790E9B61F3")]
#[inline]
pub fn _0xed6b56790e9b61f3(p0: i32, p1: i32, p2: i32) {
    invoke(0xED6B56790E9B61F3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xEDE015BFB4DBF0BE` — Native ID `0xEDE015BFB4DBF0BE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEDE015BFB4DBF0BE`
/// - C++ signature: `void _0xEDE015BFB4DBF0BE(int p0, int p1, int p2)`
#[doc(alias = "_0xEDE015BFB4DBF0BE")]
#[doc(alias = "N_0xEDE015BFB4DBF0BE")]
#[inline]
pub fn _0xede015bfb4dbf0be(p0: i32, p1: i32, p2: i32) {
    invoke(0xEDE015BFB4DBF0BE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xEE566962A01B2640` — Native ID `0xEE566962A01B2640` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEE566962A01B2640`
/// - C++ signature: `BOOL _0xEE566962A01B2640(int p0)`
#[doc(alias = "_0xEE566962A01B2640")]
#[doc(alias = "N_0xEE566962A01B2640")]
#[inline]
pub fn _0xee566962a01b2640(p0: i32) -> bool {
    invoke(0xEE566962A01B2640, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xEF0DACEE0FEC2E10` — Native ID `0xEF0DACEE0FEC2E10` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF0DACEE0FEC2E10`
/// - C++ signature: `void _0xEF0DACEE0FEC2E10(int p0, int p1, float p2)`
#[doc(alias = "_0xEF0DACEE0FEC2E10")]
#[doc(alias = "N_0xEF0DACEE0FEC2E10")]
#[inline]
pub fn _0xef0dacee0fec2e10(p0: i32, p1: i32, p2: f32) {
    invoke(0xEF0DACEE0FEC2E10, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xEF18DF7F60B7E66F` — Native ID `0xEF18DF7F60B7E66F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF18DF7F60B7E66F`
/// - C++ signature: `void _0xEF18DF7F60B7E66F(int p0)`
#[doc(alias = "_0xEF18DF7F60B7E66F")]
#[doc(alias = "N_0xEF18DF7F60B7E66F")]
#[inline]
pub fn _0xef18df7f60b7e66f(p0: i32) {
    invoke(0xEF18DF7F60B7E66F, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xEF211A4EE7D4075D` — Native ID `0xEF211A4EE7D4075D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xEF211A4EE7D4075D`
/// - C++ signature: `BOOL _0xEF211A4EE7D4075D(Any p0, BOOL p1)`
#[doc(alias = "_0xEF211A4EE7D4075D")]
#[doc(alias = "N_0xEF211A4EE7D4075D")]
#[inline]
pub fn _0xef211a4ee7d4075d(p0: Any, p1: bool) -> bool {
    invoke(0xEF211A4EE7D4075D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xF03D6B0B7AB5351B` — Native ID `0xF03D6B0B7AB5351B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF03D6B0B7AB5351B`
/// - C++ signature: `void _0xF03D6B0B7AB5351B(int p0, int p1, Any p2)`
#[doc(alias = "_0xF03D6B0B7AB5351B")]
#[doc(alias = "N_0xF03D6B0B7AB5351B")]
#[inline]
pub fn _0xf03d6b0b7ab5351b(p0: i32, p1: i32, p2: Any) {
    invoke(0xF03D6B0B7AB5351B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xF1FD815062F68265` — Native ID `0xF1FD815062F68265` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF1FD815062F68265`
/// - C++ signature: `BOOL _0xF1FD815062F68265(int p0, int p1)`
#[doc(alias = "_0xF1FD815062F68265")]
#[doc(alias = "N_0xF1FD815062F68265")]
#[inline]
pub fn _0xf1fd815062f68265(p0: i32, p1: i32) -> bool {
    invoke(0xF1FD815062F68265, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xF3129B08E12A6992` — Native ID `0xF3129B08E12A6992` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF3129B08E12A6992`
/// - C++ signature: `void _0xF3129B08E12A6992(int p0)`
#[doc(alias = "_0xF3129B08E12A6992")]
#[doc(alias = "N_0xF3129B08E12A6992")]
#[inline]
pub fn _0xf3129b08e12a6992(p0: i32) {
    invoke(0xF3129B08E12A6992, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xF5FA75CD1DB37E7D` — Native ID `0xF5FA75CD1DB37E7D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF5FA75CD1DB37E7D`
/// - C++ signature: `BOOL _0xF5FA75CD1DB37E7D(int p0, int p1, BOOL p2)`
#[doc(alias = "_0xF5FA75CD1DB37E7D")]
#[doc(alias = "N_0xF5FA75CD1DB37E7D")]
#[inline]
pub fn _0xf5fa75cd1db37e7d(p0: i32, p1: i32, p2: bool) -> bool {
    invoke(0xF5FA75CD1DB37E7D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xF625BBF071B1E61D` — Native ID `0xF625BBF071B1E61D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF625BBF071B1E61D`
/// - C++ signature: `BOOL _0xF625BBF071B1E61D(Entity p0, Vector3 p1, int p2, int p3)`
#[doc(alias = "_0xF625BBF071B1E61D")]
#[doc(alias = "N_0xF625BBF071B1E61D")]
#[inline]
pub fn _0xf625bbf071b1e61d(p0: Entity, p1: Vector3, p2: i32, p3: i32) -> bool {
    invoke(0xF625BBF071B1E61D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `AUDIO::_0xF705EC66ECA84EBE` — Native ID `0xF705EC66ECA84EBE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF705EC66ECA84EBE`
/// - C++ signature: `BOOL _0xF705EC66ECA84EBE(int p0)`
#[doc(alias = "_0xF705EC66ECA84EBE")]
#[doc(alias = "N_0xF705EC66ECA84EBE")]
#[inline]
pub fn _0xf705ec66eca84ebe(p0: i32) -> bool {
    invoke(0xF705EC66ECA84EBE, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xF71B58FBDB6F515E` — Native ID `0xF71B58FBDB6F515E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF71B58FBDB6F515E`
/// - C++ signature: `void _0xF71B58FBDB6F515E(Entity p0)`
#[doc(alias = "_0xF71B58FBDB6F515E")]
#[doc(alias = "N_0xF71B58FBDB6F515E")]
#[inline]
pub fn _0xf71b58fbdb6f515e(p0: Entity) {
    invoke(0xF71B58FBDB6F515E, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xF9A6FCBE6C5EBDEC` — Native ID `0xF9A6FCBE6C5EBDEC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF9A6FCBE6C5EBDEC`
/// - C++ signature: `void _0xF9A6FCBE6C5EBDEC(Entity p0, int p1, Any p2, int p3, int p4, int p5)`
#[doc(alias = "_0xF9A6FCBE6C5EBDEC")]
#[doc(alias = "N_0xF9A6FCBE6C5EBDEC")]
#[inline]
pub fn _0xf9a6fcbe6c5ebdec(p0: Entity, p1: i32, p2: Any, p3: i32, p4: i32, p5: i32) {
    invoke(0xF9A6FCBE6C5EBDEC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `AUDIO::_0xF9B42C6F01A39E88` — Native ID `0xF9B42C6F01A39E88` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF9B42C6F01A39E88`
/// - C++ signature: `BOOL _0xF9B42C6F01A39E88(BOOL p0)`
#[doc(alias = "_0xF9B42C6F01A39E88")]
#[doc(alias = "N_0xF9B42C6F01A39E88")]
#[inline]
pub fn _0xf9b42c6f01a39e88(p0: bool) -> bool {
    invoke(0xF9B42C6F01A39E88, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xFBC5DA887D632DD1` — Native ID `0xFBC5DA887D632DD1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFBC5DA887D632DD1`
/// - C++ signature: `int _0xFBC5DA887D632DD1(int p0)`
#[doc(alias = "_0xFBC5DA887D632DD1")]
#[doc(alias = "N_0xFBC5DA887D632DD1")]
#[inline]
pub fn _0xfbc5da887d632dd1(p0: i32) -> i32 {
    invoke(0xFBC5DA887D632DD1, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_0xFCBF9A1833FF0D29` — Native ID `0xFCBF9A1833FF0D29` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFCBF9A1833FF0D29`
/// - C++ signature: `BOOL _0xFCBF9A1833FF0D29(Entity p0, Hash p1, BOOL p2)`
#[doc(alias = "_0xFCBF9A1833FF0D29")]
#[doc(alias = "N_0xFCBF9A1833FF0D29")]
#[inline]
pub fn _0xfcbf9a1833ff0d29(p0: Entity, p1: Hash, p2: bool) -> bool {
    invoke(0xFCBF9A1833FF0D29, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_0xFD2745E884486216` — Native ID `0xFD2745E884486216` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFD2745E884486216`
/// - C++ signature: `void _0xFD2745E884486216(int p0, BOOL p1)`
#[doc(alias = "_0xFD2745E884486216")]
#[doc(alias = "N_0xFD2745E884486216")]
#[inline]
pub fn _0xfd2745e884486216(p0: i32, p1: bool) {
    invoke(0xFD2745E884486216, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_0xFDA0BC869A81E87B` — Native ID `0xFDA0BC869A81E87B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFDA0BC869A81E87B`
/// - C++ signature: `int _0xFDA0BC869A81E87B(int p0, Any p1)`
#[doc(alias = "_0xFDA0BC869A81E87B")]
#[doc(alias = "N_0xFDA0BC869A81E87B")]
#[inline]
pub fn _0xfda0bc869a81e87b(p0: i32, p1: Any) -> i32 {
    invoke(0xFDA0BC869A81E87B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_CLEAR_CONVERSATION_HISTORY_FOR_SCRIPTED_CONVERSATION` — Native ID `0xCADBD4B810AEDBD1` (`guide`).
///
/// - FiveM Lua alias: `_ClearConversationHistoryForScriptedConversation`
/// - C++ signature: `void _CLEAR_CONVERSATION_HISTORY_FOR_SCRIPTED_CONVERSATION(int p0)`
#[doc(alias = "_CLEAR_CONVERSATION_HISTORY_FOR_SCRIPTED_CONVERSATION")]
#[doc(alias = "_ClearConversationHistoryForScriptedConversation")]
#[inline]
pub fn _clear_conversation_history_for_scripted_conversation(p0: i32) {
    invoke(0xCADBD4B810AEDBD1, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_CREATE_NEW_SCRIPTED_PED_AMBIENT_SPEECH` — Native ID `0x9C643B9A8D1B2E3B` (`guide`).
///
/// - FiveM Lua alias: `_CreateNewScriptedPedAmbientSpeech`
/// - C++ signature: `Hash _CREATE_NEW_SCRIPTED_PED_AMBIENT_SPEECH(Entity p0, Any p1)`
#[doc(alias = "_CREATE_NEW_SCRIPTED_PED_AMBIENT_SPEECH")]
#[doc(alias = "_CreateNewScriptedPedAmbientSpeech")]
#[inline]
pub fn _create_new_scripted_ped_ambient_speech(p0: Entity, p1: Any) -> Hash {
    invoke(0x9C643B9A8D1B2E3B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_GET_LAST_PLAYED_SPEECH_FOR_PED` — Native ID `0x897996699400483D` (`guide`).
///
/// - FiveM Lua alias: `_GetLastPlayedSpeechForPed`
/// - C++ signature: `Hash _GET_LAST_PLAYED_SPEECH_FOR_PED(Entity p0)`
#[doc(alias = "_GET_LAST_PLAYED_SPEECH_FOR_PED")]
#[doc(alias = "_GetLastPlayedSpeechForPed")]
#[inline]
pub fn _get_last_played_speech_for_ped(p0: Entity) -> Hash {
    invoke(0x897996699400483D, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_IS_ANY_CONVERSATION_PLAYING` — Native ID `0x0FE6A1905D353621` (`guide`).
///
/// - FiveM Lua alias: `_IsAnyConversationPlaying`
/// - C++ signature: `BOOL _IS_ANY_CONVERSATION_PLAYING(BOOL p0)`
#[doc(alias = "_IS_ANY_CONVERSATION_PLAYING")]
#[doc(alias = "_IsAnyConversationPlaying")]
#[inline]
pub fn _is_any_conversation_playing(p0: bool) -> bool {
    invoke(0x0FE6A1905D353621, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_IS_PED_IN_ANY_CONVERSATION` — Native ID `0xEE263907AB4E780E` (`guide`).
///
/// - FiveM Lua alias: `_IsPedInAnyConversation`
/// - C++ signature: `BOOL _IS_PED_IN_ANY_CONVERSATION(Entity p0, BOOL p1)`
#[doc(alias = "_IS_PED_IN_ANY_CONVERSATION")]
#[doc(alias = "_IsPedInAnyConversation")]
#[inline]
pub fn _is_ped_in_any_conversation(p0: Entity, p1: bool) -> bool {
    invoke(0xEE263907AB4E780E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AUDIO::_IS_SCRIPTED_CONVERSATION_CREATED` — Native ID `0x282AFA82276AFB26` (`guide`).
///
/// - FiveM Lua alias: `_IsScriptedConversationCreated`
/// - C++ signature: `BOOL _IS_SCRIPTED_CONVERSATION_CREATED(int p0)`
#[doc(alias = "_IS_SCRIPTED_CONVERSATION_CREATED")]
#[doc(alias = "_IsScriptedConversationCreated")]
#[inline]
pub fn _is_scripted_conversation_created(p0: i32) -> bool {
    invoke(0x282AFA82276AFB26, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_IS_SCRIPTED_CONVERSION_ONGOING` — Native ID `0xF5F5E1980FE3A8F1` (`guide`).
///
/// - FiveM Lua alias: `_IsScriptedConversionOngoing`
/// - C++ signature: `BOOL _IS_SCRIPTED_CONVERSION_ONGOING(int p0)`
#[doc(alias = "_IS_SCRIPTED_CONVERSION_ONGOING")]
#[doc(alias = "_IsScriptedConversionOngoing")]
#[inline]
pub fn _is_scripted_conversion_ongoing(p0: i32) -> bool {
    invoke(0xF5F5E1980FE3A8F1, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_PLAY_SOUND_FROM_SCRIPTED_PED_AMBIENT_SPEECH` — Native ID `0xC38393964E7013EC` (`guide`).
///
/// - FiveM Lua alias: `_PlaySoundFromScriptedPedAmbientSpeech`
/// - C++ signature: `int _PLAY_SOUND_FROM_SCRIPTED_PED_AMBIENT_SPEECH(int p0)`
#[doc(alias = "_PLAY_SOUND_FROM_SCRIPTED_PED_AMBIENT_SPEECH")]
#[doc(alias = "_PlaySoundFromScriptedPedAmbientSpeech")]
#[inline]
pub fn _play_sound_from_scripted_ped_ambient_speech(p0: i32) -> i32 {
    invoke(0xC38393964E7013EC, |args| {
        push_arg(args, &p0);
    })
}

/// `AUDIO::_SET_WHISTLE_CONFIG_FOR_PED` — Native ID `0x7439640C669C97E5` (`guide`).
///
/// - FiveM Lua alias: `_SetWhistleConfigForPed`
/// - C++ signature: `void _SET_WHISTLE_CONFIG_FOR_PED(Entity p0, int p1, float p2)`
#[doc(alias = "_SET_WHISTLE_CONFIG_FOR_PED")]
#[doc(alias = "_SetWhistleConfigForPed")]
#[inline]
pub fn _set_whistle_config_for_ped(p0: Entity, p1: i32, p2: f32) {
    invoke(0x7439640C669C97E5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_STOP_ALL_SCRIPTED_CONVERSIONS` — Native ID `0x4877AC4CC9AA6EB7` (`guide`).
///
/// - FiveM Lua alias: `_StopAllScriptedConversions`
/// - C++ signature: `void _STOP_ALL_SCRIPTED_CONVERSIONS(BOOL p0, BOOL p1, BOOL p2)`
#[doc(alias = "_STOP_ALL_SCRIPTED_CONVERSIONS")]
#[doc(alias = "_StopAllScriptedConversions")]
#[inline]
pub fn _stop_all_scripted_conversions(p0: bool, p1: bool, p2: bool) {
    invoke(0x4877AC4CC9AA6EB7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AUDIO::_TRIGGER_MUSIC_EVENT_WITH_HASH` — Native ID `0x4B2BD70BFA29E6A0` (`guide`).
///
/// - FiveM Lua alias: `_TriggerMusicEventWithHash`
/// - C++ signature: `BOOL _TRIGGER_MUSIC_EVENT_WITH_HASH(Hash p0)`
#[doc(alias = "_TRIGGER_MUSIC_EVENT_WITH_HASH")]
#[doc(alias = "_TriggerMusicEventWithHash")]
#[inline]
pub fn _trigger_music_event_with_hash(p0: Hash) -> bool {
    invoke(0x4B2BD70BFA29E6A0, |args| {
        push_arg(args, &p0);
    })
}
