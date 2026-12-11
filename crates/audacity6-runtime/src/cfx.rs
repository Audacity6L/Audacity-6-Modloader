//! FiveM / CitizenFX server & script primitives in idiomatic Rust.
//!
//! Mirrors FiveM's Lua scripting API so server resources can be written in Rust:
//! - `create_thread` (`Citizen.CreateThread`)
//! - `register_net_event` / `add_event_handler` (`RegisterNetEvent`, `AddEventHandler`)
//! - `trigger_event` / `trigger_client_event` / `trigger_server_event`
//! - `register_command` (`RegisterCommand`)
//! - `global_state()` / `StateBag` (`GlobalState`, `Entity(e).state`)
//! - `export_fn` / `get_export` (`exports(...)`)
//! - `register_player`, `get_players`, `get_player_name`, `get_player_ped`, `drop_player`

use std::any::Any;
use std::cell::Cell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, OnceLock, RwLock};
use std::thread::JoinHandle;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use audacity6_types::Ped;

use crate::backend::wait;

/// Numeric network source ID for a connected player (`source` in FiveM Lua).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerId {
    /// Server console (`source == 0`).
    Server,
    /// Connected player slot (`source >= 1`).
    Client(u32),
    /// Broadcast target (`-1` in `TriggerClientEvent(..., -1, ...)`).
    All,
}

impl PlayerId {
    /// Numeric FiveM-compatible source ID (`0` = server, `-1` = all, `>= 1` = client).
    pub const fn raw(self) -> i32 {
        match self {
            Self::Server => 0,
            Self::Client(id) => id as i32,
            Self::All => -1,
        }
    }
}

/// Connected player metadata stored in [`ServerRuntime`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerInfo {
    pub id: u32,
    pub name: String,
    pub ped: Ped,
    pub identifiers: Vec<String>,
    pub ping_ms: u32,
}

/// Serialized arguments passed to FiveM-style events (`TriggerEvent`, `TriggerClientEvent`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EventPayload {
    pub args: Vec<Value>,
}

impl EventPayload {
    /// Creates an empty payload.
    pub fn empty() -> Self {
        Self { args: Vec::new() }
    }

    /// Creates a payload from JSON-serializable values.
    pub fn from_values(args: Vec<Value>) -> Self {
        Self { args }
    }

    /// Reads typed argument at index `idx`.
    pub fn arg<T: serde::de::DeserializeOwned>(&self, idx: usize) -> Option<T> {
        self.args.get(idx).and_then(|v| serde_json::from_value(v.clone()).ok())
    }
}

/// Queued network event emitted by `TriggerClientEvent` / `TriggerServerEvent` for transport layers.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OutboundNetEvent {
    pub name: String,
    pub target: PlayerId,
    pub payload: EventPayload,
}

/// Context passed into [`register_command`] callbacks.
#[derive(Clone, Debug)]
pub struct CommandContext {
    pub source: PlayerId,
    pub raw_command: String,
    pub args: Vec<String>,
}

/// Replicated key-value store matching FiveM's `GlobalState` and `StateBag`.
#[derive(Default)]
pub struct StateBag {
    values: RwLock<HashMap<String, Value>>,
}

impl StateBag {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets a state bag key (`GlobalState.key = value` or `bag:set(key, value, replicated)`).
    pub fn set<T: Serialize>(&self, key: impl Into<String>, value: T) {
        if let Ok(json) = serde_json::to_value(value) {
            self.values.write().expect("state bag poisoned").insert(key.into(), json);
        }
    }

    /// Reads a typed value from the state bag.
    pub fn get<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        let guard = self.values.read().expect("state bag poisoned");
        guard.get(key).and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Removes a key from the state bag.
    pub fn remove(&self, key: &str) {
        self.values.write().expect("state bag poisoned").remove(key);
    }
}

type EventHandlerFn = Arc<dyn Fn(PlayerId, &EventPayload) + Send + Sync>;
type CommandHandlerFn = Arc<dyn Fn(&CommandContext) + Send + Sync>;
type ExportHandlerFn = Arc<dyn Fn(&[Value]) -> Value + Send + Sync>;

thread_local! {
    static EVENT_CANCELED: Cell<bool> = const { Cell::new(false) };
}

/// Central FiveM-style runtime managing events, commands, players, state bags, and exports.
#[derive(Default)]
pub struct ServerRuntime {
    net_events: RwLock<HashSet<String>>,
    handlers: RwLock<HashMap<String, Vec<EventHandlerFn>>>,
    commands: RwLock<HashMap<String, (bool, CommandHandlerFn)>>,
    players: RwLock<HashMap<u32, PlayerInfo>>,
    outbound_net_events: RwLock<VecDeque<OutboundNetEvent>>,
    exports: RwLock<HashMap<(String, String), ExportHandlerFn>>,
    global_state: StateBag,
    entity_states: RwLock<HashMap<u128, Arc<StateBag>>>,
    extensions: RwLock<HashMap<String, Box<dyn Any + Send + Sync>>>,
}

impl ServerRuntime {
    /// Global singleton runtime used by free functions (`register_net_event`, `register_command`, etc.).
    pub fn global() -> &'static Self {
        static RT: OnceLock<ServerRuntime> = OnceLock::new();
        RT.get_or_init(ServerRuntime::default)
    }

    /// Returns the global state bag (`GlobalState`).
    pub fn global_state(&self) -> &StateBag {
        &self.global_state
    }

    /// Returns (creating if absent) the state bag for an entity (`Entity(e).state`).
    pub fn entity_state(&self, entity: audacity6_types::Entity) -> Arc<StateBag> {
        let key = ((entity.a as u128) << 64) | (entity.b as u128);
        if let Some(existing) = self.entity_states.read().expect("lock poisoned").get(&key).cloned() {
            return existing;
        }
        let mut guard = self.entity_states.write().expect("lock poisoned");
        guard
            .entry(key)
            .or_insert_with(|| Arc::new(StateBag::new()))
            .clone()
    }

    /// Drains all outbound network events emitted by `trigger_client_event` / `trigger_server_event`.
    pub fn drain_outbound_events(&self) -> Vec<OutboundNetEvent> {
        let mut guard = self.outbound_net_events.write().expect("lock poisoned");
        guard.drain(..).collect()
    }

    /// Stores a custom typed server subsystem inside the runtime.
    pub fn insert_extension<T: Send + Sync + 'static>(&self, key: impl Into<String>, value: T) {
        self.extensions
            .write()
            .expect("lock poisoned")
            .insert(key.into(), Box::new(value));
    }
}

/// FiveM `Citizen.CreateThread(fn)` — spawns a managed script thread.
///
/// The closure may call [`wait`] in a loop; when running on `AudacityHook`,
/// prefer `register_hook_script` for fiber execution on the game script thread.
pub fn create_thread<F>(name: impl Into<String>, f: F) -> JoinHandle<()>
where
    F: FnOnce() + Send + 'static,
{
    std::thread::Builder::new()
        .name(name.into())
        .spawn(f)
        .expect("failed to spawn script thread")
}

/// Helper loop matching FiveM's `CreateThread(function() while true do Wait(ms) ... end end)`.
pub fn create_tick_thread<F>(name: impl Into<String>, interval_ms: u32, mut tick: F) -> JoinHandle<()>
where
    F: FnMut() -> bool + Send + 'static,
{
    create_thread(name, move || {
        while tick() {
            wait(interval_ms);
        }
    })
}

/// FiveM `RegisterNetEvent(eventName)`.
pub fn register_net_event(name: impl Into<String>) {
    ServerRuntime::global()
        .net_events
        .write()
        .expect("lock poisoned")
        .insert(name.into());
}

/// FiveM `AddEventHandler(eventName, callback)`.
pub fn add_event_handler<F>(name: impl Into<String>, handler: F)
where
    F: Fn(PlayerId, &EventPayload) + Send + Sync + 'static,
{
    ServerRuntime::global()
        .handlers
        .write()
        .expect("lock poisoned")
        .entry(name.into())
        .or_default()
        .push(Arc::new(handler));
}

/// FiveM `CancelEvent()`.
pub fn cancel_event() {
    EVENT_CANCELED.with(|c| c.set(true));
}

/// FiveM `WasEventCanceled()`.
pub fn was_event_canceled() -> bool {
    EVENT_CANCELED.with(|c| c.get())
}

/// FiveM `TriggerEvent(eventName, ...)`. Returns `false` if canceled via [`cancel_event`].
pub fn trigger_event(name: &str, source: PlayerId, payload: &EventPayload) -> bool {
    EVENT_CANCELED.with(|c| c.set(false));
    let handlers = ServerRuntime::global()
        .handlers
        .read()
        .expect("lock poisoned")
        .get(name)
        .cloned()
        .unwrap_or_default();
    for h in handlers {
        h(source, payload);
        if was_event_canceled() {
            return false;
        }
    }
    true
}

/// FiveM `TriggerClientEvent(eventName, targetPlayer, ...)`.
///
/// Queues an [`OutboundNetEvent`] in [`ServerRuntime::drain_outbound_events`] for the
/// server network layer to dispatch to connected clients.
pub fn trigger_client_event(name: impl Into<String>, target: PlayerId, payload: EventPayload) {
    ServerRuntime::global()
        .outbound_net_events
        .write()
        .expect("lock poisoned")
        .push_back(OutboundNetEvent {
            name: name.into(),
            target,
            payload,
        });
}

/// FiveM `TriggerServerEvent(eventName, ...)`.
pub fn trigger_server_event(name: impl Into<String>, payload: EventPayload) {
    ServerRuntime::global()
        .outbound_net_events
        .write()
        .expect("lock poisoned")
        .push_back(OutboundNetEvent {
            name: name.into(),
            target: PlayerId::Server,
            payload,
        });
}

/// FiveM `RegisterCommand(commandName, handler, restricted)`.
pub fn register_command<F>(name: impl Into<String>, restricted: bool, handler: F)
where
    F: Fn(&CommandContext) + Send + Sync + 'static,
{
    ServerRuntime::global()
        .commands
        .write()
        .expect("lock poisoned")
        .insert(name.into().to_ascii_lowercase(), (restricted, Arc::new(handler)));
}

/// FiveM `ExecuteCommand(commandString)`. Returns `true` if a command matched.
pub fn execute_command(source: PlayerId, command_line: &str) -> bool {
    let mut parts = command_line.split_whitespace();
    let Some(cmd) = parts.next() else {
        return false;
    };
    let args: Vec<String> = parts.map(str::to_owned).collect();
    let entry = ServerRuntime::global()
        .commands
        .read()
        .expect("lock poisoned")
        .get(&cmd.to_ascii_lowercase())
        .cloned();
    let Some((_restricted, handler)) = entry else {
        return false;
    };
    handler(&CommandContext {
        source,
        raw_command: command_line.to_owned(),
        args,
    });
    true
}

/// Registers an export function (`exports(exportName, fn)` in FiveM).
pub fn export_fn<F>(resource: impl Into<String>, name: impl Into<String>, func: F)
where
    F: Fn(&[Value]) -> Value + Send + Sync + 'static,
{
    ServerRuntime::global()
        .exports
        .write()
        .expect("lock poisoned")
        .insert((resource.into(), name.into()), Arc::new(func));
}

/// Calls an exported function from another resource (`exports[resource]:name(...)` in FiveM).
pub fn get_export(resource: &str, name: &str, args: &[Value]) -> Option<Value> {
    let func = ServerRuntime::global()
        .exports
        .read()
        .expect("lock poisoned")
        .get(&(resource.to_owned(), name.to_owned()))
        .cloned()?;
    Some(func(args))
}

/// Returns the global replicated state bag (`GlobalState`).
pub fn global_state() -> &'static StateBag {
    ServerRuntime::global().global_state()
}

/// Registers or updates a connected player in the server runtime.
pub fn register_player(info: PlayerInfo) {
    ServerRuntime::global()
        .players
        .write()
        .expect("lock poisoned")
        .insert(info.id, info);
}

/// FiveM `GetPlayers()` — returns all connected player source IDs.
pub fn get_players() -> Vec<u32> {
    let mut ids: Vec<u32> = ServerRuntime::global()
        .players
        .read()
        .expect("lock poisoned")
        .keys()
        .copied()
        .collect();
    ids.sort_unstable();
    ids
}

/// FiveM `GetPlayerName(source)`.
pub fn get_player_name(player_id: u32) -> Option<String> {
    ServerRuntime::global()
        .players
        .read()
        .expect("lock poisoned")
        .get(&player_id)
        .map(|p| p.name.clone())
}

/// FiveM `GetPlayerPed(source)`.
pub fn get_player_ped(player_id: u32) -> Ped {
    ServerRuntime::global()
        .players
        .read()
        .expect("lock poisoned")
        .get(&player_id)
        .map(|p| p.ped)
        .unwrap_or(Ped::NONE)
}

/// FiveM `DropPlayer(source, reason)`.
pub fn drop_player(player_id: u32, reason: &str) -> bool {
    let removed = ServerRuntime::global()
        .players
        .write()
        .expect("lock poisoned")
        .remove(&player_id)
        .is_some();
    if removed {
        trigger_event(
            "playerDropped",
            PlayerId::Client(player_id),
            &EventPayload::from_values(vec![Value::String(reason.to_owned())]),
        );
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn events_commands_and_state_work() {
        register_net_event("audacity6:testEvent");
        add_event_handler("audacity6:testEvent", |_src, payload| {
            let val: i32 = payload.arg(0).unwrap_or_default();
            global_state().set("last_test_val", val);
        });
        assert!(trigger_event(
            "audacity6:testEvent",
            PlayerId::Client(1),
            &EventPayload::from_values(vec![json!(42)])
        ));
        assert_eq!(global_state().get::<i32>("last_test_val"), Some(42));

        register_command("heal", false, |ctx| {
            global_state().set("last_cmd_arg", ctx.args.first().cloned().unwrap_or_default());
        });
        assert!(execute_command(PlayerId::Client(1), "heal full"));
        assert_eq!(global_state().get::<String>("last_cmd_arg").as_deref(), Some("full"));
    }
}
