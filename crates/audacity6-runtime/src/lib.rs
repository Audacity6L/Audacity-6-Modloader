//! Runtime execution layer and FiveM-equivalent scripting framework for GTA VI.
//!
//! All 6,829 native wrappers in `audacity6-natives` route through [`invoke`], which
//! dispatches to the active [`NativeBackend`]:
//! - [`HookBackend`]: calls live natives inside GTA VI via `AudacityHook.dll` / `ViceHook.dll`.
//! - [`ServerBackend`]: runs FiveM-style server scripts headlessly, forwarding or
//!   intercepting native calls (ready for RPC sync or a GTA VI PC dedicated invoker).

pub mod backend;
pub mod cfx;
pub mod hook;
pub mod resource_abi;
pub mod spatial;
pub mod world;

pub use backend::{
    invoke, invoke_raw, native_exists, push_arg, set_backend, wait, HookBackend, NativeBackend,
    NativeCallRecord, ServerBackend,
};
pub use cfx::{
    add_event_handler, cancel_event, create_thread, create_tick_thread, drop_player,
    execute_command, export_fn, get_export, get_player_name, get_player_ped, get_players,
    global_state, register_command, register_net_event, register_player, trigger_client_event,
    trigger_event, trigger_server_event, was_event_canceled, CommandContext, EventPayload,
    OutboundNetEvent, PlayerId, PlayerInfo, ServerRuntime, StateBag,
};
pub use hook::{
    block_game_input, create_texture, draw_image, draw_rect, draw_text, game_base, game_version,
    hook_version, log_line, register_keyboard_handler, show_notification, spawn_object,
    spawn_ped, spawn_vehicle, unregister_keyboard_handler,
};
pub use resource_abi::{
    ResourceHostApi, ResourceStartFn, ResourceStopFn, RESOURCE_ABI_VERSION,
};
pub use spatial::{NetId, RoutingBucket, SpatialGrid};
pub use world::{
    ClientEntityReport, ClientSyncBatch, EntityData, EntityFlags, EntityKind, InteriorManager,
    InteriorPatch, ObjectData, OwnershipPolicy, PedData, PedTask, PlayerAvatarData, ServerWorld,
    SyncConfig, SyncOp, TransformState, VehicleData, WorldEntity, WorldEnvironment,
};
