//! Rust SDK for GTA VI mods (`audacity6-sdk`).
//!
//! Write mod packages (`mod_entry!`) or `.asi` plugins (`plugin!`) using native
//! Rust functions (`natives::player::player_ped_id()`) or Lua-style
//! aliases (`lua::PlayerPedId()`).

pub mod easy;
pub mod events;
pub mod extras;
pub mod menu;
pub mod modentry;
pub mod save;
pub mod timer;

pub use easy::{is_key_down, is_key_just_pressed, Key, Player, Ui, World};
pub use modentry::{ModApi, ModLog};
pub use events::{Event, Watcher};
pub use menu::{ListMenu, MenuInput};
pub use save::Store;
pub use timer::Timers;
pub use audacity6_modapi as modapi;
pub use audacity6_natives as natives;
pub use audacity6_natives::lua;
pub use audacity6_offsets as offsets;
pub use audacity6_runtime as runtime;
pub use audacity6_types as types;

/// Everything needed by most server scripts and client plugins.
pub mod prelude {
    pub use crate::easy::{is_key_down, is_key_just_pressed, Key, Player, Ui, World};
    pub use crate::natives;
    pub use crate::offsets::{self, BuildOffsets, OffsetRegistry, XBOX_SERIES_1_0_2_1};
    pub use crate::runtime::{
        self, add_event_handler, block_game_input, cancel_event, create_thread,
        create_tick_thread, drop_player, execute_command, export_fn, game_base, game_version,
        get_export, get_player_name, get_player_ped, get_players, global_state, hook_version,
        log_line, native_exists, register_command, register_net_event, register_player,
        set_backend, show_notification, spawn_object, spawn_ped, spawn_vehicle,
        trigger_client_event, trigger_event, trigger_server_event, wait, ClientEntityReport,
        ClientSyncBatch, CommandContext, EntityData, EntityFlags, EntityKind, EventPayload,
        HookBackend, InteriorManager, InteriorPatch, NativeBackend, NetId, ObjectData,
        OwnershipPolicy, PedData, PedTask, PlayerAvatarData, PlayerId, PlayerInfo,
        ResourceHostApi, ResourceStartFn, ResourceStopFn, RoutingBucket, ServerBackend,
        ServerRuntime, ServerWorld, SpatialGrid, StateBag, SyncConfig, SyncOp, TransformState,
        VehicleData, WorldEntity, WorldEnvironment, RESOURCE_ABI_VERSION,
    };
    pub use crate::types::{
        get_hash_key, joaat, vec3, Any, Bool32, Cell, Confidence, Entity, Hash, ModelKey,
        NativeId, Object, Ped, Vector3, Vehicle,
    };
    pub use serde_json::json;
}

/// Generates a Windows `DllMain` + `scriptRegister`/`scriptUnregister` entrypoint
/// so a Rust `cdylib` compiles directly into a `.asi` plugin for `AudacityHook.dll`.
///
/// ```ignore
/// audacity6_sdk::export_asi_script!(script_main);
/// ```
#[macro_export]
macro_rules! export_asi_script {
    ($entry:path) => {
        #[cfg(windows)]
        const _: () = {
            use ::std::ffi::c_void;

            extern "C" fn __audacity6_script_entry() {
                if let Ok(hook) = $crate::runtime::HookBackend::connect() {
                    $crate::runtime::set_backend(::std::sync::Arc::new(hook));
                }
                let f: fn() = $entry;
                f();
            }

            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn DllMain(
                module: *mut c_void,
                reason: u32,
                _reserved: *mut c_void,
            ) -> i32 {
                const DLL_PROCESS_ATTACH: u32 = 1;
                const DLL_PROCESS_DETACH: u32 = 0;
                if let Ok(exports) = $crate::offsets::HookExports::resolve_loaded() {
                    if reason == DLL_PROCESS_ATTACH {
                        unsafe { (exports.script_register)(module, __audacity6_script_entry) };
                    } else if reason == DLL_PROCESS_DETACH {
                        unsafe { (exports.script_unregister)(module) };
                    }
                }
                1
            }
        };
    };
}

/// Zero-boilerplate GTA VI `.asi` script macro.
///
/// Automatically generates `DllMain`, connects `AudacityHook.dll`, waits until the
/// loading screen finishes, and calls `on_tick(me)` every frame!
///
/// ```ignore
/// use audacity6_sdk::prelude::*;
///
/// audacity6_sdk::plugin! {
///     on_start: || {
///         Ui::notify("My script active! F8 = +$50,000");
///     },
///     on_tick: |me| {
///         if is_key_just_pressed(Key::F8) {
///             me.add_cash(50_000);
///         }
///     }
/// }
/// ```
#[macro_export]
macro_rules! plugin {
    (
        on_start: $start:expr,
        on_tick: $tick:expr $(,)?
    ) => {
        fn __audacity6_plugin_main() {
            $crate::easy::run_plugin_loop($start, $tick);
        }
        $crate::export_asi_script!(__audacity6_plugin_main);
    };
    (
        on_tick: $tick:expr $(,)?
    ) => {
        $crate::plugin! {
            on_start: || {},
            on_tick: $tick,
        }
    };
}

/// Exports `a6_mod_init`/`a6_mod_tick`/`a6_mod_stop` for the `a6modloader` mod loader.
///
/// The loader drives the frame loop: `on_tick(me)` runs once per call and only while
/// the game is not loading and the player exists. `on_stop` is optional.
///
/// ```ignore
/// audacity6_sdk::mod_entry! {
///     id: "hello_mod",
///     on_start: || ModLog::info("loaded"),
///     on_tick: |me| {},
///     on_stop: || ModLog::info("stopped"),
/// }
/// ```
#[macro_export]
macro_rules! mod_entry {
    (
        id: $id:expr,
        on_start: $start:expr,
        on_tick: $tick:expr,
        on_stop: $stop:expr $(,)?
    ) => {
        #[unsafe(no_mangle)]
        pub extern "C-unwind" fn a6_mod_init(api: *const $crate::modapi::abi::A6Api) -> i32 {
            if api.is_null() {
                return 1;
            }
            $crate::modentry::set_api(api, $id);
            match $crate::runtime::HookBackend::connect() {
                Ok(hook) => $crate::runtime::set_backend(::std::sync::Arc::new(hook)),
                Err(e) => {
                    $crate::ModLog::info(&::std::format!("hook connect failed: {e:?}"));
                    return 2;
                }
            }
            let f: fn() = $start;
            f();
            0
        }

        #[unsafe(no_mangle)]
        pub extern "C-unwind" fn a6_mod_tick() {
            if !$crate::World::is_loading() {
                if let Some(me) = $crate::Player::me() {
                    let f: fn($crate::Player) = $tick;
                    f(me);
                }
            }
        }

        #[unsafe(no_mangle)]
        pub extern "C-unwind" fn a6_mod_stop() {
            let f: fn() = $stop;
            f();
        }
    };
    (
        id: $id:expr,
        on_start: $start:expr,
        on_tick: $tick:expr $(,)?
    ) => {
        $crate::mod_entry! {
            id: $id,
            on_start: $start,
            on_tick: $tick,
            on_stop: || {},
        }
    };
}
