//! High-level ergonomic API for writing GTA VI `.asi` scripts in Rust with minimal boilerplate.
//!
//! ```ignore
//! use audacity6_sdk::prelude::*;
//!
//! audacity6_sdk::plugin! {
//!     on_start: || {
//!         Ui::notify("Mein GTA 6 Script ist aktiv!");
//!     },
//!     on_tick: |me| {
//!         if is_key_just_pressed(Key::F8) {
//!             me.heal();
//!             me.clear_wanted();
//!             Ui::notify("Healed & Wanted Cleared!");
//!         }
//!     }
//! }
//! ```

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::natives::{
    cam, clock, dlc, entity, fire, graphics, inventory, itemset, misc, ped, player, vehicle,
    volume, weapon,
};
use crate::runtime;
use crate::types::{joaat, Any, Entity, Ped, Vector3, Vehicle};

/// Internal entry loop used by [`crate::plugin!`].
#[doc(hidden)]
pub fn run_plugin_loop<S, T>(on_start: S, mut on_tick: T)
where
    S: FnOnce(),
    T: FnMut(Player),
{
    on_start();
    loop {
        if !World::is_loading() {
            if let Some(me) = Player::me() {
                on_tick(me);
            }
        }
        runtime::wait(0);
    }
}

/// Common keyboard keys for [`is_key_down`] and [`is_key_just_pressed`].
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Backspace = 0x08,
    Tab = 0x09,
    Enter = 0x0D,
    Shift = 0x10,
    Ctrl = 0x11,
    Alt = 0x12,
    Escape = 0x1B,
    Space = 0x20,
    Left = 0x25,
    Up = 0x26,
    Right = 0x27,
    Down = 0x28,
    A = 0x41,
    B = 0x42,
    C = 0x43,
    D = 0x44,
    E = 0x45,
    F = 0x46,
    G = 0x47,
    H = 0x48,
    I = 0x49,
    J = 0x4A,
    K = 0x4B,
    L = 0x4C,
    M = 0x4D,
    N = 0x4E,
    O = 0x4F,
    P = 0x50,
    Q = 0x51,
    R = 0x52,
    S = 0x53,
    T = 0x54,
    U = 0x55,
    V = 0x56,
    W = 0x57,
    X = 0x58,
    Y = 0x59,
    Z = 0x5A,
    Num0 = 0x60,
    Num1 = 0x61,
    Num2 = 0x62,
    Num3 = 0x63,
    Num4 = 0x64,
    Num5 = 0x65,
    Num6 = 0x66,
    Num7 = 0x67,
    Num8 = 0x68,
    Num9 = 0x69,
    F1 = 0x70,
    F2 = 0x71,
    F3 = 0x72,
    F4 = 0x73,
    F5 = 0x74,
    F6 = 0x75,
    F7 = 0x76,
    F8 = 0x77,
    F9 = 0x78,
    F10 = 0x79,
    F11 = 0x7A,
    F12 = 0x7B,
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn GetAsyncKeyState(v_key: i32) -> i16;
    fn GetForegroundWindow() -> *mut c_void;
    fn GetWindowThreadProcessId(h_wnd: *mut c_void, lpdw_process_id: *mut u32) -> u32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn VirtualQuery(
        lp_address: *const c_void,
        lp_buffer: *mut MemoryBasicInformation,
        dw_length: usize,
    ) -> usize;
}

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct MemoryBasicInformation {
    base_address: *mut c_void,
    allocation_base: *mut c_void,
    allocation_protect: u32,
    partition_id: u16,
    region_size: usize,
    state: u32,
    protect: u32,
    type_: u32,
}

#[cfg(windows)]
fn is_game_foreground() -> bool {
    // SAFETY: read-only Win32 foreground window PID check.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid == GetCurrentProcessId()
    }
}

#[cfg(not(windows))]
fn is_game_foreground() -> bool {
    false
}

/// Returns `true` while `key` is held down and the GTA VI window has focus.
pub fn is_key_down(key: Key) -> bool {
    if !is_game_foreground() {
        return false;
    }
    #[cfg(windows)]
    {
        // SAFETY: standard Win32 key state query.
        unsafe { (GetAsyncKeyState(key as i32) as u16 & 0x8000) != 0 }
    }
    #[cfg(not(windows))]
    {
        let _ = key;
        false
    }
}

/// Returns `true` once when `key` transitions from up to down (with 150ms debounce).
pub fn is_key_just_pressed(key: Key) -> bool {
    static STATE: OnceLock<Mutex<HashMap<u32, (bool, Option<Instant>)>>> = OnceLock::new();
    let map = STATE.get_or_init(|| Mutex::new(HashMap::new()));
    let down = is_key_down(key);
    let now = Instant::now();
    let mut guard = map.lock().unwrap_or_else(|e| e.into_inner());
    let entry = guard.entry(key as u32).or_insert((false, None));
    let was_down = entry.0;
    entry.0 = down;
    if down && !was_down {
        if let Some(prev) = entry.1 {
            if now.saturating_duration_since(prev) < Duration::from_millis(150) {
                return false;
            }
        }
        entry.1 = Some(now);
        return true;
    }
    false
}

/// High-level wrapper around the active GTA VI player ped (`PLAYER_PED_ID()`).
#[derive(Clone, Copy, Debug)]
pub struct Player {
    ped: Ped,
}

impl Player {
    /// Returns the active player ped if valid in the current frame.
    pub fn me() -> Option<Self> {
        let p = player::player_ped_id();
        p.is_valid().then_some(Self { ped: p })
    }

    /// Raw 16-byte GTA VI [`Ped`] handle for direct `natives::*` calls.
    #[inline]
    pub const fn ped(self) -> Ped {
        self.ped
    }

    /// Current world position of the player.
    pub fn pos(self) -> Vector3 {
        entity::get_entity_coords(self.ped, false)
    }

    /// Forward unit vector of the player.
    pub fn forward(self) -> Vector3 {
        entity::get_entity_forward_vector(self.ped)
    }

    /// Position `meters` directly in front of the player.
    pub fn pos_in_front(self, meters: f32) -> Vector3 {
        let p = self.pos();
        let f = self.forward();
        Vector3::new(p.x + f.x * meters, p.y + f.y * meters, p.z)
    }

    /// Teleports the player to `pos`.
    pub fn teleport(self, pos: Vector3) {
        entity::set_entity_coords(self.ped, pos, false, false, false, false, -1.0);
    }

    /// Restores full health (`200 HP`) and refills stamina.
    pub fn heal(self) {
        entity::set_entity_health(self.ped, 200, Entity::NONE, false, false);
        ped::_restore_ped_stamina(self.ped, 100.0);
    }

    /// Enables or disables invincibility (God Mode).
    pub fn set_god_mode(self, enabled: bool) {
        entity::set_entity_invincible(self.ped, enabled);
        entity::set_entity_can_be_damaged(self.ped, !enabled);
    }

    /// Immediately clears the player's wanted level.
    pub fn clear_wanted(self) {
        player::clear_player_wanted_level(self.ped);
    }

    /// Enables or disables Never Wanted.
    pub fn set_never_wanted(self, enabled: bool) {
        if enabled {
            player::clear_player_wanted_level(self.ped);
        }
        player::_set_disable_player_wanted_level(self.ped, enabled);
    }

    /// Enables or disables infinite ammo without reloading.
    pub fn set_infinite_ammo(self, enabled: bool) {
        weapon::set_ped_infinite_ammo_clip(self.ped, enabled);
    }

    /// Sets movement speed multiplier (`1.0` = normal, `1.5`..`2.0` = fast).
    pub fn set_speed(self, multiplier: f32) {
        ped::set_ped_move_rate_override(self.ped, multiplier);
    }

    /// Refills stamina and disables depletion while called.
    pub fn unlimited_stamina(self) {
        ped::_set_stamina_depletion_multiplier(self.ped, 0.0);
        ped::_restore_ped_stamina(self.ped, 100.0);
    }

    /// Returns the vehicle the player is currently in, if any.
    pub fn vehicle(self) -> Option<Vehicle> {
        let v = ped::get_vehicle_ped_is_using(self.ped, false);
        v.is_valid().then_some(v)
    }

    /// Repairs the player's current vehicle, if in one.
    pub fn repair_vehicle(self) -> bool {
        if let Some(v) = self.vehicle() {
            vehicle::set_vehicle_fixed(v);
            vehicle::set_vehicle_body_health(v, 1000.0);
            return true;
        }
        false
    }

    /// Adds `amount` dollars directly to the player's live GTA VI `CInventory` cash (`0x7C407083`).
    /// Returns the new cash balance on success.
    pub fn add_cash(self, amount: i64) -> Option<i64> {
        add_player_inventory_cash(runtime::game_base(), self.ped, amount)
    }

    /// Gives a weapon collection/loadout hash to the player.
    pub fn give_weapon_collection(self, collection_hash: u32, loadout_hash: u32) {
        weapon::_give_weapon_collection_to_ped(self.ped, collection_hash, loadout_hash);
    }

    /// Sets ammo count for an ammo type hash (e.g. `joaat("AMMO_PISTOL")`).
    pub fn set_ammo(self, ammo_type_hash: u32, count: i32) {
        weapon::set_ped_ammo_by_type(self.ped, ammo_type_hash, count, 0);
    }

    /// Swaps the player's model to a 64-bit GTA VI `ModelKey` (streaming it first).
    /// Returns `true` if the model was valid and `SET_PLAYER_MODEL` was invoked.
    pub fn set_model(self, model_key: crate::types::ModelKey) -> bool {
        set_player_model_64(model_key)
    }
}

/// Requests a 64-bit `ModelKey`, waits briefly for it to load, and calls `PLAYER::SET_PLAYER_MODEL`.
pub fn set_player_model_64(model_key: crate::types::ModelKey) -> bool {
    use crate::runtime::{invoke, push_arg};
    if model_key == 0 {
        return false;
    }
    let valid: bool = invoke(0xF848_F103_C6D3_7271, |args| {
        push_arg(args, &model_key);
    });
    if !valid {
        return false;
    }
    let _: () = invoke(0x9DB9_03CF_05D7_01C5, |args| {
        push_arg(args, &model_key);
        push_arg(args, &false);
    });
    for _ in 0..40 {
        let loaded: bool = invoke(0x622A_2E49_ED7C_4747, |args| {
            push_arg(args, &model_key);
        });
        if loaded {
            break;
        }
        runtime::wait(0);
    }
    let pidx = player::get_player_index();
    let _: () = invoke(0x895C_EAF9_12BF_C7FF, |args| {
        push_arg(args, &pidx);
        push_arg(args, &model_key);
        push_arg(args, &false);
    });
    true
}

/// High-level world utilities.
pub struct World;

impl World {
    /// Returns `true` while GTA VI's loading screen is active or the screen is not faded in yet.
    pub fn is_loading() -> bool {
        dlc::get_is_loading_screen_active() || !cam::is_screen_faded_in()
    }

    /// Sets in-game clock time (`hour: 0..23`, `minute: 0..59`).
    pub fn set_time(hour: i32, minute: i32) {
        clock::set_clock_time(hour, minute, 0, true);
    }

    /// Sets game time scale (`1.0` = normal, `0.5` = slow motion).
    pub fn set_time_scale(scale: f32) {
        misc::set_time_scale(scale);
    }

    /// Triggers an explosion at `pos`.
    pub fn explode(pos: Vector3) {
        fire::add_explosion(pos, 2, 1.0, true, false, 0.5);
    }

    /// Spawns a vehicle by 64-bit GTA VI `ModelKey` at `pos` with `heading` (radians).
    pub fn spawn_vehicle(model_key: u64, pos: Vector3, heading: f32) -> Option<Vehicle> {
        runtime::spawn_vehicle(model_key, pos, heading)
    }

    /// Spawns a ped by 64-bit GTA VI `ModelKey` at `pos` with `heading` (radians).
    pub fn spawn_ped(model_key: u64, pos: Vector3, heading: f32) -> Option<Ped> {
        runtime::spawn_ped(model_key, pos, heading)
    }

    /// Spawns a pickup (weapon/health/item hash) at `pos`.
    pub fn spawn_pickup(pickup_hash: u32, pos: Vector3, amount: i32) -> Entity {
        crate::natives::object::create_pickup(
            pickup_hash,
            pos,
            0,
            amount,
            true,
            0,
            0,
            1.0,
            Entity::NONE,
            0,
        )
    }

    /// Enumerates living peds within `radius` meters around `me` (excluding `me`).
    pub fn nearby_peds(me: Player, radius: f32) -> Vec<Ped> {
        let mut out = Vec::new();
        let pos = me.pos();
        let diam = radius * 2.0;
        let scale = Vector3::new(diam, diam, diam);
        let mut vol = volume::_create_volume_by_hash(joaat("VOLSPHERE"), pos, Vector3::ZERO, scale);
        if vol == 0 {
            vol = volume::_create_volume_by_hash(joaat("VOLBOX"), pos, Vector3::ZERO, scale);
        }
        if vol != 0 {
            let iset = itemset::create_itemset(true);
            if iset != 0 {
                let n = entity::_get_entities_in_volume(vol, iset, 1)
                    .max(itemset::get_itemset_size(iset))
                    .min(128);
                for i in 0..n {
                    let item = itemset::get_indexed_item_in_itemset(i, iset);
                    let p = misc::_get_entity_from_item(item);
                    if p.is_valid()
                        && p != me.ped
                        && !ped::is_ped_dead_or_dying(p, true)
                        && !out.contains(&p)
                    {
                        out.push(p);
                    }
                }
                itemset::destroy_itemset(iset);
            }
            volume::delete_volume(vol);
        }
        out
    }
}

/// Simple 2D overlay & notification helpers.
pub struct Ui;

impl Ui {
    /// Shows a toast notification in the corner of the screen.
    pub fn notify(text: &str) {
        runtime::show_notification(text);
    }

    /// Writes a line to `mods/AudacityHook.log`.
    pub fn log(text: &str) {
        runtime::log_line(text);
    }

    /// Draws a filled rectangle (`x, y, w, h` in `0.0..1.0`, `rgba` = `0xRRGGBBAA`).
    pub fn draw_box(x: f32, y: f32, w: f32, h: f32, rgba: u32) {
        runtime::draw_rect(x, y, w, h, rgba);
    }

    /// Draws UTF-8 text (`align`: `0` left, `1` center, `2` right).
    pub fn draw_text(text: &str, x: f32, y: f32, size: f32, rgba: u32, align: i32) {
        runtime::draw_text(text, x, y, size, rgba, align);
    }

    /// Loads a PNG/JPEG/BMP image from disk for [`Ui::draw_image`]. Returns texture ID (`> 0`).
    pub fn load_texture(path: &str) -> i32 {
        runtime::create_texture(path)
    }

    /// Draws a loaded image (`x, y, w, h` in `0.0..1.0`; `h <= 0.0` preserves aspect ratio).
    pub fn draw_image(texture_id: i32, x: f32, y: f32, w: f32, h: f32, opacity: f32) {
        runtime::draw_image(texture_id, x, y, w, h, opacity);
    }

    /// Draws a sleek top-left status badge in one call.
    pub fn draw_pill(text: &str) {
        runtime::draw_rect(0.012, 0.044, 0.18, 0.025, 0x0A0814B0);
        runtime::draw_rect(0.012, 0.044, 0.003, 0.025, 0x00E5FFDD);
        runtime::draw_text(text, 0.019, 0.0485, 0.013, 0xE8FAFFFF, 0);
    }

    /// Projects a 3D world position onto normalized 2D screen coordinates (`0.0..1.0`).
    /// Returns `None` if the point is behind the camera or off-screen.
    pub fn world_to_screen(pos: Vector3) -> Option<(f32, f32)> {
        let mut sx_cell: u64 = 0;
        let mut sy_cell: u64 = 0;
        let ok = graphics::get_screen_coord_from_world_coord(
            pos,
            Any::from(&mut sx_cell as *mut u64 as u64),
            Any::from(&mut sy_cell as *mut u64 as u64),
        );
        if !ok {
            return None;
        }
        let sx = f32::from_bits(sx_cell as u32);
        let sy = f32::from_bits(sy_cell as u32);
        if sx.is_finite() && sy.is_finite() && (-0.2..=1.2).contains(&sx) && (-0.2..=1.2).contains(&sy) {
            Some((sx, sy))
        } else {
            None
        }
    }

    /// Draws floating 3D world text at `pos`, automatically scaled by distance from the camera.
    /// Returns `true` if drawn on screen.
    pub fn draw_text_3d(pos: Vector3, text: &str, base_size: f32, rgba: u32) -> bool {
        let Some((sx, sy)) = Self::world_to_screen(pos) else {
            return false;
        };
        let cam_pos = cam::get_final_rendered_cam_coord();
        let dx = pos.x - cam_pos.x;
        let dy = pos.y - cam_pos.y;
        let dz = pos.z - cam_pos.z;
        let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(1.5);
        let scaled = (base_size * (5.0 / dist)).clamp(0.010, base_size * 2.2);
        runtime::draw_text(text, sx, sy, scaled, rgba, 1);
        true
    }
}

// ─── Verified GTA VI 1.0.2.1 CInventory Cash Helper ──────────────────────────

#[cfg(windows)]
fn is_mem_accessible(addr: usize, len: usize, writable: bool) -> bool {
    const MEM_COMMIT: u32 = 0x1000;
    const PAGE_GUARD: u32 = 0x100;
    const PAGE_NOACCESS: u32 = 0x01;
    let mask = if writable {
        0x04 | 0x08 | 0x40 | 0x80
    } else {
        0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80
    };
    if addr < 0x1_0000 || len == 0 {
        return false;
    }
    let Some(end) = addr.checked_add(len) else {
        return false;
    };
    let mut cur = addr;
    while cur < end {
        let mut mbi = MemoryBasicInformation::default();
        // SAFETY: querying page protection with initialized struct.
        let ret = unsafe {
            VirtualQuery(
                cur as *const c_void,
                &mut mbi,
                std::mem::size_of::<MemoryBasicInformation>(),
            )
        };
        if ret == 0 || mbi.state != MEM_COMMIT {
            return false;
        }
        if (mbi.protect & PAGE_GUARD) != 0
            || (mbi.protect & PAGE_NOACCESS) != 0
            || (mbi.protect & mask) == 0
        {
            return false;
        }
        let region_end = (mbi.base_address as usize).saturating_add(mbi.region_size);
        if region_end <= cur {
            return false;
        }
        cur = region_end;
    }
    true
}

#[cfg(not(windows))]
fn is_mem_accessible(_addr: usize, _len: usize, _writable: bool) -> bool {
    false
}

fn safe_read<T: Copy>(addr: usize) -> Option<T> {
    if !is_mem_accessible(addr, std::mem::size_of::<T>(), false) {
        return None;
    }
    // SAFETY: VirtualQuery verified readable committed pages.
    Some(unsafe { (addr as *const T).read_unaligned() })
}

fn safe_read_ptr(addr: usize) -> Option<usize> {
    safe_read::<usize>(addr).filter(|&p| p >= 0x1_0000)
}

fn safe_write<T: Copy>(addr: usize, val: T) -> bool {
    if !is_mem_accessible(addr, std::mem::size_of::<T>(), true) {
        return false;
    }
    // SAFETY: VirtualQuery verified writable committed pages.
    unsafe { (addr as *mut T).write_unaligned(val) };
    true
}

fn add_player_inventory_cash(game_base: usize, me: Ped, delta: i64) -> Option<i64> {
    const RVA_INVENTORY_MGR_PTR: usize = 0x0A92_2BD8;
    const CASH_ITEM_HASH: u32 = 0x7C40_7083;

    if game_base < 0x1_0000 || !me.is_valid() {
        return None;
    }
    let inv_id = inventory::_inventory_get_inventory_id_from_ped(me) as u32;
    let inv_mgr = safe_read_ptr(game_base + RVA_INVENTORY_MGR_PTR)?;
    let cap_groups = safe_read::<u32>(inv_mgr + 0x77C8)?;
    let groups_ptr = safe_read_ptr(inv_mgr + 0x77D0)?;

    let mut cinv = None;
    for g in 0..(cap_groups as usize).min(256) {
        let group_addr = groups_ptr + g * 0x110;
        let ctrl = safe_read::<[u8; 16]>(group_addr)?;
        for s in 0..16 {
            if (ctrl[s] & 0x80) != 0 {
                continue;
            }
            let slot = group_addr + 16 + s * 16;
            if safe_read::<u32>(slot) == Some(inv_id) {
                cinv = safe_read_ptr(slot + 8);
                break;
            }
        }
        if cinv.is_some() {
            break;
        }
    }

    let container = safe_read_ptr(cinv? + 0x10)?;
    let table = container + 0x60;
    let item_cap = safe_read::<u32>(table)?;
    let item_groups = safe_read_ptr(table + 8)?;

    let mut last_after = None;
    for g in 0..(item_cap as usize).min(256) {
        let group_addr = item_groups + g * 0x190;
        let Some(ctrl) = safe_read::<[u8; 16]>(group_addr) else {
            break;
        };
        for s in 0..16 {
            if (ctrl[s] & 0x80) != 0 {
                continue;
            }
            let slot = group_addr + 16 + s * 24;
            let Some(item_ptr) = safe_read_ptr(slot + 0x10) else {
                continue;
            };
            let hash = safe_read_ptr(item_ptr + 0x38)
                .and_then(|info| safe_read::<u32>(info + 0x08))
                .unwrap_or(0);
            if hash == CASH_ITEM_HASH {
                if let Some(before) = safe_read::<i64>(item_ptr + 0x18) {
                    let target = before.saturating_add(delta).max(0);
                    if safe_write::<i64>(item_ptr + 0x18, target) {
                        last_after = Some(target);
                    }
                }
            }
        }
    }
    last_after
}
