//! Server-authoritative OneSync world controller for 30–100+ players on GTA VI's map.
//!
//! Features:
//! - Spatial AOI / scope culling via [`SpatialGrid`] + [`RoutingBucket`] dimensions
//! - Automatic entity ownership migration (`AutoNearest` / `LockedTo` / `ServerOnly`)
//! - Revision-based delta compression + per-client tick packet budgets (prevents lag spikes)
//! - Full CRUD & live control for **Peds**, **Vehicles**, **Objects**, **Players**, and **Interiors/IPLs**

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use audacity6_types::{Hash, ModelKey, Vector3, joaat};

use crate::spatial::{NetId, RoutingBucket, SpatialGrid};

/// High-level entity classification replicated between server and clients.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityKind {
    Player,
    Ped,
    Vehicle,
    Object,
}

/// Determines which client simulates physics/AI for a networked entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OwnershipPolicy {
    /// Automatically assigns ownership to the nearest player inside the entity's scope.
    AutoNearest,
    /// Keeps ownership pinned to a specific client player ID.
    LockedTo(u32),
    /// Server-controlled only (no client takes simulation ownership).
    ServerOnly,
}

/// 3D transform and velocity replicated for networked entities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TransformState {
    pub position: Vector3,
    pub rotation: Vector3,
    pub velocity: Vector3,
    pub heading: f32,
}

/// Common entity state shared across peds, vehicles, objects, and players.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct EntityFlags {
    pub health: i32,
    pub max_health: i32,
    pub frozen: bool,
    pub invincible: bool,
    pub visible: bool,
    pub alpha: u8,
    pub collision: bool,
}

impl Default for EntityFlags {
    fn default() -> Self {
        Self {
            health: 200,
            max_health: 200,
            frozen: false,
            invincible: false,
            visible: true,
            alpha: 255,
            collision: true,
        }
    }
}

/// Server-commanded AI / task state for networked peds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum PedTask {
    #[default]
    Idle,
    Wander,
    GoTo {
        target: Vector3,
        speed: f32,
    },
    EnterVehicle {
        vehicle: NetId,
        seat: i32,
    },
    Scenario(Hash),
}

/// Replicated state specific to Peds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PedData {
    pub armor: i32,
    pub weapons: Vec<(Hash, i32)>,
    pub in_vehicle: Option<(NetId, i32)>,
    pub task: PedTask,
}

/// Replicated state specific to Vehicles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VehicleData {
    pub engine_on: bool,
    /// `0` unlocked, `1` default, `2` locked, `4` locked inside, etc.
    pub doors_locked: i32,
    pub doors_open: [bool; 8],
    /// `0` default, `1` off, `2` on, `3` high beams.
    pub lights_mode: i32,
    pub siren_on: bool,
    pub engine_health: f32,
    pub primary_color: i32,
    pub secondary_color: i32,
    pub mod_kit: i32,
    pub mods: Vec<(i32, i32)>,
    pub plate: String,
    pub exploded: bool,
    /// Monotonically incremented whenever `repair_vehicle` is called.
    pub repair_seq: u32,
}

impl Default for VehicleData {
    fn default() -> Self {
        Self {
            engine_on: false,
            doors_locked: 1,
            doors_open: [false; 8],
            lights_mode: 0,
            siren_on: false,
            engine_health: 1000.0,
            primary_color: 0,
            secondary_color: 0,
            mod_kit: 0,
            mods: Vec::new(),
            plate: "AUDACITY".to_owned(),
            exploded: false,
            repair_seq: 0,
        }
    }
}

/// Replicated state specific to Objects/Props.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectData {
    pub dynamic_physics: bool,
    pub tint_index: i32,
    pub place_on_ground: bool,
}

/// Replicated state specific to Players.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerAvatarData {
    pub player_id: u32,
    pub name: String,
    pub armor: i32,
    pub weapons: Vec<(Hash, i32)>,
}

/// Typed payload per entity kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EntityData {
    Player(PlayerAvatarData),
    Ped(PedData),
    Vehicle(VehicleData),
    Object(ObjectData),
}

/// Server-authoritative entity record stored inside [`ServerWorld`].
#[derive(Clone, Debug)]
pub struct WorldEntity {
    pub net_id: NetId,
    pub model_key: ModelKey,
    pub kind: EntityKind,
    pub bucket: RoutingBucket,
    pub ownership_policy: OwnershipPolicy,
    pub owner: Option<u32>,
    pub transform: TransformState,
    pub flags: EntityFlags,
    pub data: EntityData,
    pub revision: u64,
    transform_rev: u64,
    flags_rev: u64,
    data_rev: u64,
}

/// Interior / IPL mutation replicated to clients in the target [`RoutingBucket`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum InteriorPatch {
    SetEntitySet {
        interior_id: i32,
        set_name: String,
        set_hash: Hash,
        active: bool,
        bucket: RoutingBucket,
    },
    SetIpl {
        ipl_name: String,
        ipl_hash: Hash,
        active: bool,
        bucket: RoutingBucket,
    },
    SetDoor {
        door_hash: Hash,
        locked: bool,
        open_ratio: f32,
        bucket: RoutingBucket,
    },
    PinInterior {
        interior_id: i32,
        pinned: bool,
        bucket: RoutingBucket,
    },
}

/// Server-authoritative interior, entity-set, IPL, and door state per routing bucket.
#[derive(Clone, Debug, Default)]
pub struct InteriorManager {
    pub entity_sets: HashMap<(RoutingBucket, i32, Hash), (String, bool)>,
    pub ipls: HashMap<(RoutingBucket, Hash), (String, bool)>,
    pub doors: HashMap<(RoutingBucket, Hash), (bool, f32)>,
    pub pinned: HashMap<(RoutingBucket, i32), bool>,
    revision: u64,
    changelog: Vec<(u64, InteriorPatch)>,
}

impl InteriorManager {
    fn push_patch(&mut self, patch: InteriorPatch) {
        self.revision += 1;
        self.changelog.push((self.revision, patch));
    }

    pub fn set_entity_set(&mut self, bucket: RoutingBucket, interior_id: i32, set_name: &str, active: bool) {
        let hash = joaat(set_name);
        self.entity_sets
            .insert((bucket, interior_id, hash), (set_name.to_owned(), active));
        self.push_patch(InteriorPatch::SetEntitySet {
            interior_id,
            set_name: set_name.to_owned(),
            set_hash: hash,
            active,
            bucket,
        });
    }

    pub fn set_ipl(&mut self, bucket: RoutingBucket, ipl_name: &str, active: bool) {
        let hash = joaat(ipl_name);
        self.ipls.insert((bucket, hash), (ipl_name.to_owned(), active));
        self.push_patch(InteriorPatch::SetIpl {
            ipl_name: ipl_name.to_owned(),
            ipl_hash: hash,
            active,
            bucket,
        });
    }

    pub fn set_door(&mut self, bucket: RoutingBucket, door_hash: Hash, locked: bool, open_ratio: f32) {
        let clamped = open_ratio.clamp(-1.0, 1.0);
        self.doors.insert((bucket, door_hash), (locked, clamped));
        self.push_patch(InteriorPatch::SetDoor {
            door_hash,
            locked,
            open_ratio: clamped,
            bucket,
        });
    }

    pub fn pin_interior(&mut self, bucket: RoutingBucket, interior_id: i32, pinned: bool) {
        self.pinned.insert((bucket, interior_id), pinned);
        self.push_patch(InteriorPatch::PinInterior {
            interior_id,
            pinned,
            bucket,
        });
    }

    /// Snapshots all active interior states for a client entering `bucket`.
    pub fn snapshot_for_bucket(&self, bucket: RoutingBucket) -> Vec<InteriorPatch> {
        let mut out = Vec::new();
        for (&(b, hash), (name, active)) in &self.ipls {
            if b == bucket {
                out.push(InteriorPatch::SetIpl {
                    ipl_name: name.clone(),
                    ipl_hash: hash,
                    active: *active,
                    bucket,
                });
            }
        }
        for (&(b, interior_id), &pinned) in &self.pinned {
            if b == bucket && pinned {
                out.push(InteriorPatch::PinInterior {
                    interior_id,
                    pinned,
                    bucket,
                });
            }
        }
        for (&(b, interior_id, set_hash), (set_name, active)) in &self.entity_sets {
            if b == bucket {
                out.push(InteriorPatch::SetEntitySet {
                    interior_id,
                    set_name: set_name.clone(),
                    set_hash,
                    active: *active,
                    bucket,
                });
            }
        }
        for (&(b, door_hash), &(locked, open_ratio)) in &self.doors {
            if b == bucket {
                out.push(InteriorPatch::SetDoor {
                    door_hash,
                    locked,
                    open_ratio,
                    bucket,
                });
            }
        }
        out
    }
}

/// Synchronized global time, weather, and traffic/ped density.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldEnvironment {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub time_frozen: bool,
    pub weather_hash: Hash,
    pub ped_density: f32,
    pub traffic_density: f32,
}

impl Default for WorldEnvironment {
    fn default() -> Self {
        Self {
            hour: 12,
            minute: 0,
            second: 0,
            time_frozen: false,
            weather_hash: joaat("CLEAR"),
            ped_density: 1.0,
            traffic_density: 1.0,
        }
    }
}

/// Tuning parameters for 30–100+ player zero-lag spatial synchronization.
#[derive(Clone, Copy, Debug)]
pub struct SyncConfig {
    /// Grid cell size in meters (default: `250.0`).
    pub cell_size: f32,
    /// Maximum distance at which entities enter a player's scope (default: `350.0`).
    pub scope_radius: f32,
    /// Distance threshold for high-rate updates (default: `120.0`).
    pub near_radius: f32,
    /// Update interval in ms for near entities (default: `50` = 20 Hz).
    pub near_interval_ms: u64,
    /// Update interval in ms for distant in-scope entities (default: `200` = 5 Hz).
    pub far_interval_ms: u64,
    /// Hard cap on delta `Update` ops sent to one client per tick (prevents bandwidth spikes).
    pub max_updates_per_client_per_tick: usize,
    /// Reject client position reports claiming impossible teleport speeds (meters/sec).
    pub max_client_speed_mps: f32,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            cell_size: 250.0,
            scope_radius: 350.0,
            near_radius: 120.0,
            near_interval_ms: 50,
            far_interval_ms: 200,
            max_updates_per_client_per_tick: 64,
            max_client_speed_mps: 350.0,
        }
    }
}

/// Replication command emitted by [`ServerWorld::step_sync`] for one client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SyncOp {
    Spawn {
        net_id: NetId,
        model_key: ModelKey,
        kind: EntityKind,
        transform: TransformState,
        flags: EntityFlags,
        data: EntityData,
        owner: Option<u32>,
    },
    Update {
        net_id: NetId,
        revision: u64,
        transform: Option<TransformState>,
        flags: Option<EntityFlags>,
        data: Option<EntityData>,
        owner: Option<u32>,
    },
    Despawn {
        net_id: NetId,
    },
    InteriorUpdate(InteriorPatch),
    WorldEnv(WorldEnvironment),
}

/// Outbound replication batch targeted at a specific client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClientSyncBatch {
    pub player_id: u32,
    pub ops: Vec<SyncOp>,
}

/// Client-to-server simulation report for entities owned by that client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClientEntityReport {
    pub net_id: NetId,
    pub transform: TransformState,
    pub health: Option<i32>,
    pub dt_secs: f32,
}

#[derive(Clone, Copy, Debug)]
struct ReplicatedView {
    revision: u64,
    transform_rev: u64,
    flags_rev: u64,
    data_rev: u64,
    last_sent_ms: u64,
    owner: Option<u32>,
}

#[derive(Debug)]
struct PlayerScope {
    avatar_net_id: NetId,
    bucket: RoutingBucket,
    position: Vector3,
    known_entities: HashMap<NetId, ReplicatedView>,
    last_interior_rev: u64,
    last_env_rev: u64,
}

/// Server-authoritative world managing players, peds, vehicles, objects, and interiors.
pub struct ServerWorld {
    config: SyncConfig,
    next_net_id: u64,
    grid: SpatialGrid,
    entities: HashMap<NetId, WorldEntity>,
    players: HashMap<u32, PlayerScope>,
    interiors: InteriorManager,
    environment: WorldEnvironment,
    env_revision: u64,
    query_scratch: Vec<NetId>,
}

impl ServerWorld {
    /// Creates a new [`ServerWorld`] with the given [`SyncConfig`].
    pub fn new(config: SyncConfig) -> Self {
        Self {
            grid: SpatialGrid::new(config.cell_size),
            config,
            next_net_id: 1,
            entities: HashMap::with_capacity(2048),
            players: HashMap::with_capacity(128),
            interiors: InteriorManager::default(),
            environment: WorldEnvironment::default(),
            env_revision: 1,
            query_scratch: Vec::with_capacity(256),
        }
    }

    /// Returns the world's synchronization config.
    pub fn config(&self) -> SyncConfig {
        self.config
    }

    /// Returns the total number of live networked entities.
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// Returns the number of connected players tracked by the world.
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Gets a read-only reference to a networked entity.
    pub fn entity(&self, net_id: NetId) -> Option<&WorldEntity> {
        self.entities.get(&net_id)
    }

    fn alloc_net_id(&mut self) -> NetId {
        let id = NetId(self.next_net_id);
        self.next_net_id += 1;
        id
    }

    fn insert_entity(&mut self, mut ent: WorldEntity) -> NetId {
        let net_id = ent.net_id;
        self.grid.upsert(net_id, ent.bucket, ent.transform.position);
        ent.revision = 1;
        ent.transform_rev = 1;
        ent.flags_rev = 1;
        ent.data_rev = 1;
        self.entities.insert(net_id, ent);
        net_id
    }

    // ---- Player Lifecycle & Routing Buckets ----

    /// Adds a player and their replicated avatar ped to the world.
    pub fn add_player(
        &mut self,
        player_id: u32,
        name: impl Into<String>,
        model_key: ModelKey,
        position: Vector3,
        bucket: RoutingBucket,
    ) -> NetId {
        let net_id = self.alloc_net_id();
        let name_str = name.into();
        self.insert_entity(WorldEntity {
            net_id,
            model_key,
            kind: EntityKind::Player,
            bucket,
            ownership_policy: OwnershipPolicy::LockedTo(player_id),
            owner: Some(player_id),
            transform: TransformState {
                position,
                ..Default::default()
            },
            flags: EntityFlags::default(),
            data: EntityData::Player(PlayerAvatarData {
                player_id,
                name: name_str,
                armor: 0,
                weapons: Vec::new(),
            }),
            revision: 1,
            transform_rev: 1,
            flags_rev: 1,
            data_rev: 1,
        });
        self.players.insert(
            player_id,
            PlayerScope {
                avatar_net_id: net_id,
                bucket,
                position,
                known_entities: HashMap::with_capacity(128),
                last_interior_rev: 0,
                last_env_rev: 0,
            },
        );
        net_id
    }

    /// Removes a player and despawns their avatar entity.
    pub fn remove_player(&mut self, player_id: u32) -> bool {
        let Some(scope) = self.players.remove(&player_id) else {
            return false;
        };
        self.delete_entity(scope.avatar_net_id);
        true
    }

    /// Updates a player's world position (updates spatial grid immediately).
    pub fn set_player_position(&mut self, player_id: u32, pos: Vector3) -> bool {
        let Some(scope) = self.players.get_mut(&player_id) else {
            return false;
        };
        scope.position = pos;
        let avatar_id = scope.avatar_net_id;
        self.set_entity_coords(avatar_id, pos)
    }

    /// Returns a player's current world position, if present.
    pub fn player_position(&self, player_id: u32) -> Option<Vector3> {
        self.players.get(&player_id).map(|s| s.position)
    }

    /// Moves a player into another [`RoutingBucket`] (e.g. apartment/heist interior).
    pub fn set_player_routing_bucket(&mut self, player_id: u32, bucket: RoutingBucket) -> bool {
        let Some(scope) = self.players.get_mut(&player_id) else {
            return false;
        };
        if scope.bucket == bucket {
            return true;
        }
        scope.bucket = bucket;
        // Force fresh interior snapshot for the new bucket on next sync tick.
        scope.last_interior_rev = 0;
        let avatar_id = scope.avatar_net_id;
        self.set_entity_routing_bucket(avatar_id, bucket)
    }

    /// Moves any entity into another [`RoutingBucket`].
    pub fn set_entity_routing_bucket(&mut self, net_id: NetId, bucket: RoutingBucket) -> bool {
        let Some(ent) = self.entities.get_mut(&net_id) else {
            return false;
        };
        ent.bucket = bucket;
        ent.revision += 1;
        let pos = ent.transform.position;
        self.grid.upsert(net_id, bucket, pos);
        true
    }

    // ---- Spawning & Deleting Entities (Ped / Vehicle / Object) ----

    /// Spawns a server-managed Ped.
    pub fn spawn_ped(
        &mut self,
        model_key: ModelKey,
        position: Vector3,
        heading: f32,
        bucket: RoutingBucket,
        ownership: OwnershipPolicy,
    ) -> NetId {
        let net_id = self.alloc_net_id();
        let owner = match ownership {
            OwnershipPolicy::LockedTo(id) => Some(id),
            _ => None,
        };
        self.insert_entity(WorldEntity {
            net_id,
            model_key,
            kind: EntityKind::Ped,
            bucket,
            ownership_policy: ownership,
            owner,
            transform: TransformState {
                position,
                heading,
                ..Default::default()
            },
            flags: EntityFlags::default(),
            data: EntityData::Ped(PedData::default()),
            revision: 1,
            transform_rev: 1,
            flags_rev: 1,
            data_rev: 1,
        })
    }

    /// Spawns a server-managed Vehicle.
    pub fn spawn_vehicle(
        &mut self,
        model_key: ModelKey,
        position: Vector3,
        heading: f32,
        bucket: RoutingBucket,
        ownership: OwnershipPolicy,
    ) -> NetId {
        let net_id = self.alloc_net_id();
        let owner = match ownership {
            OwnershipPolicy::LockedTo(id) => Some(id),
            _ => None,
        };
        self.insert_entity(WorldEntity {
            net_id,
            model_key,
            kind: EntityKind::Vehicle,
            bucket,
            ownership_policy: ownership,
            owner,
            transform: TransformState {
                position,
                heading,
                ..Default::default()
            },
            flags: EntityFlags {
                health: 1000,
                max_health: 1000,
                ..Default::default()
            },
            data: EntityData::Vehicle(VehicleData::default()),
            revision: 1,
            transform_rev: 1,
            flags_rev: 1,
            data_rev: 1,
        })
    }

    /// Spawns a server-managed Object/Prop.
    pub fn spawn_object(
        &mut self,
        model_key: ModelKey,
        position: Vector3,
        rotation: Vector3,
        bucket: RoutingBucket,
        dynamic_physics: bool,
    ) -> NetId {
        let net_id = self.alloc_net_id();
        self.insert_entity(WorldEntity {
            net_id,
            model_key,
            kind: EntityKind::Object,
            bucket,
            ownership_policy: OwnershipPolicy::ServerOnly,
            owner: None,
            transform: TransformState {
                position,
                rotation,
                ..Default::default()
            },
            flags: EntityFlags::default(),
            data: EntityData::Object(ObjectData {
                dynamic_physics,
                tint_index: 0,
                place_on_ground: false,
            }),
            revision: 1,
            transform_rev: 1,
            flags_rev: 1,
            data_rev: 1,
        })
    }

    /// Deletes any entity (`Ped`, `Vehicle`, `Object`, or `Player` avatar) and schedules despawn for clients.
    pub fn delete_entity(&mut self, net_id: NetId) -> bool {
        self.grid.remove(net_id);
        self.entities.remove(&net_id).is_some()
    }

    // ---- Common Entity Controls ----

    fn mark_transform_dirty(ent: &mut WorldEntity) {
        ent.revision += 1;
        ent.transform_rev = ent.revision;
    }

    fn mark_flags_dirty(ent: &mut WorldEntity) {
        ent.revision += 1;
        ent.flags_rev = ent.revision;
    }

    fn mark_data_dirty(ent: &mut WorldEntity) {
        ent.revision += 1;
        ent.data_rev = ent.revision;
    }

    pub fn set_entity_coords(&mut self, net_id: NetId, pos: Vector3) -> bool {
        let Some(ent) = self.entities.get_mut(&net_id) else {
            return false;
        };
        ent.transform.position = pos;
        Self::mark_transform_dirty(ent);
        let bucket = ent.bucket;
        self.grid.upsert(net_id, bucket, pos);
        if let EntityData::Player(p) = &ent.data {
            if let Some(scope) = self.players.get_mut(&p.player_id) {
                scope.position = pos;
            }
        }
        true
    }

    pub fn set_entity_rotation(&mut self, net_id: NetId, rotation: Vector3, heading: f32) -> bool {
        let Some(ent) = self.entities.get_mut(&net_id) else {
            return false;
        };
        ent.transform.rotation = rotation;
        ent.transform.heading = heading;
        Self::mark_transform_dirty(ent);
        true
    }

    pub fn set_entity_velocity(&mut self, net_id: NetId, velocity: Vector3) -> bool {
        let Some(ent) = self.entities.get_mut(&net_id) else {
            return false;
        };
        ent.transform.velocity = velocity;
        Self::mark_transform_dirty(ent);
        true
    }

    pub fn freeze_entity(&mut self, net_id: NetId, frozen: bool) -> bool {
        let Some(ent) = self.entities.get_mut(&net_id) else {
            return false;
        };
        ent.flags.frozen = frozen;
        Self::mark_flags_dirty(ent);
        true
    }

    pub fn set_entity_invincible(&mut self, net_id: NetId, invincible: bool) -> bool {
        let Some(ent) = self.entities.get_mut(&net_id) else {
            return false;
        };
        ent.flags.invincible = invincible;
        Self::mark_flags_dirty(ent);
        true
    }

    pub fn set_entity_visible(&mut self, net_id: NetId, visible: bool, alpha: u8) -> bool {
        let Some(ent) = self.entities.get_mut(&net_id) else {
            return false;
        };
        ent.flags.visible = visible;
        ent.flags.alpha = alpha;
        Self::mark_flags_dirty(ent);
        true
    }

    pub fn set_entity_health(&mut self, net_id: NetId, health: i32) -> bool {
        let Some(ent) = self.entities.get_mut(&net_id) else {
            return false;
        };
        ent.flags.health = health;
        Self::mark_flags_dirty(ent);
        true
    }

    // ---- Ped Controls ----

    pub fn set_ped_into_vehicle(&mut self, ped_id: NetId, vehicle_id: NetId, seat: i32) -> bool {
        let Some(ent) = self.entities.get_mut(&ped_id) else {
            return false;
        };
        let EntityData::Ped(ped) = &mut ent.data else {
            return false;
        };
        ped.in_vehicle = Some((vehicle_id, seat));
        Self::mark_data_dirty(ent);
        true
    }

    pub fn give_ped_weapon(&mut self, ped_id: NetId, weapon_hash: Hash, ammo: i32) -> bool {
        let Some(ent) = self.entities.get_mut(&ped_id) else {
            return false;
        };
        let weapons = match &mut ent.data {
            EntityData::Ped(p) => &mut p.weapons,
            EntityData::Player(p) => &mut p.weapons,
            _ => return false,
        };
        if let Some(entry) = weapons.iter_mut().find(|(w, _)| *w == weapon_hash) {
            entry.1 = ammo;
        } else {
            weapons.push((weapon_hash, ammo));
        }
        Self::mark_data_dirty(ent);
        true
    }

    pub fn set_ped_task(&mut self, ped_id: NetId, task: PedTask) -> bool {
        let Some(ent) = self.entities.get_mut(&ped_id) else {
            return false;
        };
        let EntityData::Ped(ped) = &mut ent.data else {
            return false;
        };
        ped.task = task;
        Self::mark_data_dirty(ent);
        true
    }

    pub fn set_ped_armor(&mut self, ped_id: NetId, armor: i32) -> bool {
        let Some(ent) = self.entities.get_mut(&ped_id) else {
            return false;
        };
        match &mut ent.data {
            EntityData::Ped(p) => p.armor = armor,
            EntityData::Player(p) => p.armor = armor,
            _ => return false,
        }
        Self::mark_data_dirty(ent);
        true
    }

    // ---- Vehicle Controls ----

    fn mutate_vehicle<F: FnOnce(&mut VehicleData, &mut EntityFlags)>(&mut self, veh_id: NetId, f: F) -> bool {
        let Some(ent) = self.entities.get_mut(&veh_id) else {
            return false;
        };
        let EntityData::Vehicle(veh) = &mut ent.data else {
            return false;
        };
        f(veh, &mut ent.flags);
        Self::mark_data_dirty(ent);
        Self::mark_flags_dirty(ent);
        true
    }

    pub fn repair_vehicle(&mut self, veh_id: NetId) -> bool {
        self.mutate_vehicle(veh_id, |veh, flags| {
            veh.engine_health = 1000.0;
            veh.exploded = false;
            veh.repair_seq = veh.repair_seq.wrapping_add(1);
            flags.health = flags.max_health;
        })
    }

    pub fn set_vehicle_engine_on(&mut self, veh_id: NetId, on: bool) -> bool {
        self.mutate_vehicle(veh_id, |veh, _| veh.engine_on = on)
    }

    pub fn set_vehicle_doors_locked(&mut self, veh_id: NetId, lock_status: i32) -> bool {
        self.mutate_vehicle(veh_id, |veh, _| veh.doors_locked = lock_status)
    }

    pub fn set_vehicle_door_open(&mut self, veh_id: NetId, door_idx: usize, open: bool) -> bool {
        if door_idx >= 8 {
            return false;
        }
        self.mutate_vehicle(veh_id, |veh, _| veh.doors_open[door_idx] = open)
    }

    pub fn set_vehicle_lights(&mut self, veh_id: NetId, mode: i32) -> bool {
        self.mutate_vehicle(veh_id, |veh, _| veh.lights_mode = mode)
    }

    pub fn set_vehicle_siren(&mut self, veh_id: NetId, siren_on: bool) -> bool {
        self.mutate_vehicle(veh_id, |veh, _| veh.siren_on = siren_on)
    }

    pub fn set_vehicle_colors(&mut self, veh_id: NetId, primary: i32, secondary: i32) -> bool {
        self.mutate_vehicle(veh_id, |veh, _| {
            veh.primary_color = primary;
            veh.secondary_color = secondary;
        })
    }

    pub fn set_vehicle_plate(&mut self, veh_id: NetId, plate: impl Into<String>) -> bool {
        let plate_str = plate.into();
        self.mutate_vehicle(veh_id, |veh, _| veh.plate = plate_str)
    }

    pub fn set_vehicle_mod(&mut self, veh_id: NetId, mod_kit: i32, slot: i32, index: i32) -> bool {
        self.mutate_vehicle(veh_id, |veh, _| {
            veh.mod_kit = mod_kit;
            if let Some(m) = veh.mods.iter_mut().find(|(s, _)| *s == slot) {
                m.1 = index;
            } else {
                veh.mods.push((slot, index));
            }
        })
    }

    pub fn explode_vehicle(&mut self, veh_id: NetId) -> bool {
        self.mutate_vehicle(veh_id, |veh, flags| {
            veh.exploded = true;
            veh.engine_health = 0.0;
            flags.health = 0;
        })
    }

    // ---- Interior & IPL Controls ----

    pub fn activate_interior_entity_set(
        &mut self,
        bucket: RoutingBucket,
        interior_id: i32,
        set_name: &str,
    ) {
        self.interiors.set_entity_set(bucket, interior_id, set_name, true);
    }

    pub fn deactivate_interior_entity_set(
        &mut self,
        bucket: RoutingBucket,
        interior_id: i32,
        set_name: &str,
    ) {
        self.interiors.set_entity_set(bucket, interior_id, set_name, false);
    }

    pub fn request_ipl(&mut self, bucket: RoutingBucket, ipl_name: &str) {
        self.interiors.set_ipl(bucket, ipl_name, true);
    }

    pub fn remove_ipl(&mut self, bucket: RoutingBucket, ipl_name: &str) {
        self.interiors.set_ipl(bucket, ipl_name, false);
    }

    pub fn set_interior_door_state(
        &mut self,
        bucket: RoutingBucket,
        door_hash: Hash,
        locked: bool,
        open_ratio: f32,
    ) {
        self.interiors.set_door(bucket, door_hash, locked, open_ratio);
    }

    pub fn pin_interior(&mut self, bucket: RoutingBucket, interior_id: i32, pinned: bool) {
        self.interiors.pin_interior(bucket, interior_id, pinned);
    }

    // ---- Environment Controls ----

    pub fn set_world_time(&mut self, hour: u8, minute: u8, second: u8, frozen: bool) {
        self.environment.hour = hour % 24;
        self.environment.minute = minute % 60;
        self.environment.second = second % 60;
        self.environment.time_frozen = frozen;
        self.env_revision += 1;
    }

    pub fn set_weather(&mut self, weather_name: &str) {
        self.environment.weather_hash = joaat(weather_name);
        self.env_revision += 1;
    }

    pub fn set_population_density(&mut self, ped_density: f32, traffic_density: f32) {
        self.environment.ped_density = ped_density.clamp(0.0, 2.0);
        self.environment.traffic_density = traffic_density.clamp(0.0, 2.0);
        self.env_revision += 1;
    }

    // ---- Client Reports & Ownership ----

    /// Applies an entity state report sent by its current owning client (with anti-teleport sanity check).
    pub fn apply_client_report(&mut self, player_id: u32, report: &ClientEntityReport) -> bool {
        let Some(ent) = self.entities.get_mut(&report.net_id) else {
            return false;
        };
        if ent.owner != Some(player_id) {
            return false;
        }
        let dt = report.dt_secs.max(0.016);
        let dist = ent.transform.position.distance_to(report.transform.position);
        if dist / dt > self.config.max_client_speed_mps {
            return false;
        }
        ent.transform = report.transform;
        Self::mark_transform_dirty(ent);
        if let Some(hp) = report.health {
            ent.flags.health = hp;
            Self::mark_flags_dirty(ent);
        }
        let bucket = ent.bucket;
        let pos = ent.transform.position;
        self.grid.upsert(report.net_id, bucket, pos);
        if let EntityData::Player(p) = &ent.data {
            if let Some(scope) = self.players.get_mut(&p.player_id) {
                scope.position = pos;
            }
        }
        true
    }

    fn recompute_ownership(&mut self) {
        let scope_r2 = self.config.scope_radius * self.config.scope_radius;
        let mut updates: Vec<(NetId, Option<u32>)> = Vec::new();
        for (&net_id, ent) in &self.entities {
            match ent.ownership_policy {
                OwnershipPolicy::ServerOnly => {
                    if ent.owner.is_some() {
                        updates.push((net_id, None));
                    }
                }
                OwnershipPolicy::LockedTo(pid) => {
                    let target = self.players.contains_key(&pid).then_some(pid);
                    if ent.owner != target {
                        updates.push((net_id, target));
                    }
                }
                OwnershipPolicy::AutoNearest => {
                    let mut best: Option<(u32, f32)> = None;
                    for (&pid, pscope) in &self.players {
                        if pscope.bucket != ent.bucket {
                            continue;
                        }
                        let d2 = pscope.position.distance_squared(ent.transform.position);
                        if d2 <= scope_r2 && best.is_none_or(|(_, bd2)| d2 < bd2) {
                            best = Some((pid, d2));
                        }
                    }
                    let new_owner = best.map(|(pid, _)| pid);
                    if ent.owner != new_owner {
                        updates.push((net_id, new_owner));
                    }
                }
            }
        }
        for (net_id, new_owner) in updates {
            if let Some(ent) = self.entities.get_mut(&net_id) {
                ent.owner = new_owner;
                ent.revision += 1;
            }
        }
    }

    /// Runs one spatial AOI + delta-sync tick for all connected players (0–100+ players).
    pub fn step_sync(&mut self, now_ms: u64) -> Vec<ClientSyncBatch> {
        self.recompute_ownership();

        let scope_r2 = self.config.scope_radius * self.config.scope_radius;
        let near_r2 = self.config.near_radius * self.config.near_radius;
        let mut player_ids: Vec<u32> = self.players.keys().copied().collect();
        player_ids.sort_unstable();

        let mut batches = Vec::with_capacity(player_ids.len());
        let mut visible_set: HashSet<NetId> = HashSet::with_capacity(256);

        for pid in player_ids {
            let (bucket, player_pos, last_interior_rev, last_env_rev) = {
                let p = &self.players[&pid];
                (p.bucket, p.position, p.last_interior_rev, p.last_env_rev)
            };

            self.grid
                .query_candidates(bucket, player_pos, self.config.scope_radius, &mut self.query_scratch);

            let mut ops = Vec::new();

            if last_env_rev < self.env_revision {
                ops.push(SyncOp::WorldEnv(self.environment));
            }
            if last_interior_rev == 0 {
                for patch in self.interiors.snapshot_for_bucket(bucket) {
                    ops.push(SyncOp::InteriorUpdate(patch));
                }
            } else if last_interior_rev < self.interiors.revision {
                for (rev, patch) in &self.interiors.changelog {
                    if *rev > last_interior_rev {
                        let patch_bucket = match patch {
                            InteriorPatch::SetEntitySet { bucket, .. }
                            | InteriorPatch::SetIpl { bucket, .. }
                            | InteriorPatch::SetDoor { bucket, .. }
                            | InteriorPatch::PinInterior { bucket, .. } => *bucket,
                        };
                        if patch_bucket == bucket {
                            ops.push(SyncOp::InteriorUpdate(patch.clone()));
                        }
                    }
                }
            }

            visible_set.clear();
            let mut update_budget = self.config.max_updates_per_client_per_tick;

            let scope = self.players.get_mut(&pid).expect("player exists");
            scope.last_env_rev = self.env_revision;
            scope.last_interior_rev = self.interiors.revision;

            for &net_id in &self.query_scratch {
                let Some(ent) = self.entities.get(&net_id) else {
                    continue;
                };
                if ent.bucket != bucket {
                    continue;
                }
                let d2 = player_pos.distance_squared(ent.transform.position);
                if d2 > scope_r2 {
                    continue;
                }
                visible_set.insert(net_id);

                if let Some(view) = scope.known_entities.get_mut(&net_id) {
                    if view.revision == ent.revision && view.owner == ent.owner {
                        continue;
                    }
                    let interval = if d2 <= near_r2 {
                        self.config.near_interval_ms
                    } else {
                        self.config.far_interval_ms
                    };
                    if now_ms.saturating_sub(view.last_sent_ms) < interval {
                        continue;
                    }
                    if update_budget == 0 {
                        continue;
                    }
                    update_budget -= 1;

                    let transform = (view.transform_rev != ent.transform_rev).then_some(ent.transform);
                    let flags = (view.flags_rev != ent.flags_rev).then_some(ent.flags);
                    let data = (view.data_rev != ent.data_rev).then(|| ent.data.clone());
                    let owner = if view.owner != ent.owner { ent.owner } else { None };

                    view.revision = ent.revision;
                    view.transform_rev = ent.transform_rev;
                    view.flags_rev = ent.flags_rev;
                    view.data_rev = ent.data_rev;
                    view.last_sent_ms = now_ms;
                    view.owner = ent.owner;

                    ops.push(SyncOp::Update {
                        net_id,
                        revision: ent.revision,
                        transform,
                        flags,
                        data,
                        owner,
                    });
                } else {
                    scope.known_entities.insert(
                        net_id,
                        ReplicatedView {
                            revision: ent.revision,
                            transform_rev: ent.transform_rev,
                            flags_rev: ent.flags_rev,
                            data_rev: ent.data_rev,
                            last_sent_ms: now_ms,
                            owner: ent.owner,
                        },
                    );
                    ops.push(SyncOp::Spawn {
                        net_id,
                        model_key: ent.model_key,
                        kind: ent.kind,
                        transform: ent.transform,
                        flags: ent.flags,
                        data: ent.data.clone(),
                        owner: ent.owner,
                    });
                }
            }

            let to_despawn: Vec<NetId> = scope
                .known_entities
                .keys()
                .copied()
                .filter(|id| !visible_set.contains(id))
                .collect();
            for id in to_despawn {
                scope.known_entities.remove(&id);
                ops.push(SyncOp::Despawn { net_id: id });
            }

            if !ops.is_empty() {
                batches.push(ClientSyncBatch { player_id: pid, ops });
            }
        }

        batches
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use audacity6_types::vec3;

    #[test]
    fn scale_100_players_with_spatial_culling_and_full_controls() {
        let mut world = ServerWorld::new(SyncConfig::default());

        // Spawn 100 players spread across a 16 km x 16 km map (1.6 km apart)
        for i in 0..100u32 {
            let gx = (i % 10) as f32 * 1600.0 - 7200.0;
            let gy = (i / 10) as f32 * 1600.0 - 7200.0;
            world.add_player(i + 1, format!("Player_{}", i + 1), 0x1111_2222, vec3(gx, gy, 20.0), 0);
        }

        // Spawn peds, vehicles, objects near Player 1 (-7200, -7200) and Player 50
        let p1_pos = vec3(-7180.0, -7190.0, 20.0);
        let ped_id = world.spawn_ped(0xAAAA_0001, p1_pos, 1.5, 0, OwnershipPolicy::AutoNearest);
        let veh_id = world.spawn_vehicle(0xBBBB_0002, vec3(-7170.0, -7190.0, 20.0), 0.0, 0, OwnershipPolicy::AutoNearest);
        let obj_id = world.spawn_object(0xCCCC_0003, vec3(-7175.0, -7185.0, 20.0), Vector3::ZERO, 0, false);

        world.set_ped_into_vehicle(ped_id, veh_id, -1);
        world.give_ped_weapon(ped_id, joaat("WEAPON_PISTOL"), 120);
        world.set_vehicle_engine_on(veh_id, true);
        world.set_vehicle_doors_locked(veh_id, 2);
        world.set_vehicle_plate(veh_id, "LEONIDA");
        world.activate_interior_entity_set(0, 101, "vault_gold");
        world.request_ipl(0, "vice_club_ipl");
        world.set_interior_door_state(0, joaat("vault_door"), true, 0.0);

        let batches = world.step_sync(1000);
        assert_eq!(batches.len(), 100);

        // Player 1 receives Player 1 avatar + ped + vehicle + object + WorldEnv + 3 InteriorPatches = 8 ops (not 100+!)
        let b1 = batches.iter().find(|b| b.player_id == 1).unwrap();
        let spawn_count_p1 = b1.ops.iter().filter(|op| matches!(op, SyncOp::Spawn { .. })).count();
        assert_eq!(spawn_count_p1, 4);

        // Player 100 far away only spawns itself (1 entity), zero wasted traffic from Player 1's zone
        let b100 = batches.iter().find(|b| b.player_id == 100).unwrap();
        let spawn_count_p100 = b100.ops.iter().filter(|op| matches!(op, SyncOp::Spawn { .. })).count();
        assert_eq!(spawn_count_p100, 1);

        // Ownership automatically assigned to Player 1 for ped & vehicle
        assert_eq!(world.entity(veh_id).unwrap().owner, Some(1));

        // Delete object and confirm despawn emitted on next tick
        assert!(world.delete_entity(obj_id));
        let batches2 = world.step_sync(1200);
        let b1_2 = batches2.iter().find(|b| b.player_id == 1).unwrap();
        assert!(b1_2.ops.iter().any(|op| matches!(op, SyncOp::Despawn { net_id } if *net_id == obj_id)));
    }

    #[test]
    fn routing_buckets_isolate_interiors() {
        let mut world = ServerWorld::new(SyncConfig::default());
        world.add_player(1, "A", 1, vec3(0.0, 0.0, 0.0), 0);
        world.add_player(2, "B", 1, vec3(1.0, 1.0, 0.0), 42);
        world.activate_interior_entity_set(42, 77, "penthouse_luxury");

        let batches = world.step_sync(100);
        let b1 = batches.iter().find(|b| b.player_id == 1).unwrap();
        let b2 = batches.iter().find(|b| b.player_id == 2).unwrap();

        // Players in different routing buckets cannot see each other even 1m apart
        assert_eq!(b1.ops.iter().filter(|op| matches!(op, SyncOp::Spawn { .. })).count(), 1);
        assert_eq!(b2.ops.iter().filter(|op| matches!(op, SyncOp::Spawn { .. })).count(), 1);
        // Only Player 2 receives bucket 42's interior entity set
        assert!(b2.ops.iter().any(|op| matches!(op, SyncOp::InteriorUpdate(_))));
        assert!(!b1.ops.iter().any(|op| matches!(op, SyncOp::InteriorUpdate(_))));
    }
}
