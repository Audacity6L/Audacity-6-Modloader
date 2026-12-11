//! Safe Rust wrappers over `AudacityHook.dll` / `ViceHook.dll` overlay, input,
//! and entity-spawning exports (`mods/SDK/inc/main.h`).

use std::ffi::CString;
use std::sync::OnceLock;
use audacity6_offsets::{HookExports, KeyboardHandlerFn};
use audacity6_types::{ModelKey, Object, Ped, Vector3, Vehicle};

static CACHED_EXPORTS: OnceLock<Option<HookExports>> = OnceLock::new();

fn exports() -> Option<HookExports> {
    *CACHED_EXPORTS.get_or_init(|| HookExports::resolve_loaded().ok())
}

pub fn draw_rect(x: f32, y: f32, w: f32, h: f32, rgba: u32) {
    if let Some(ex) = exports() {
        unsafe { (ex.draw_rect)(x, y, w, h, rgba) };
    }
}

pub fn draw_text(text: &str, x: f32, y: f32, size: f32, rgba: u32, align: i32) {
    if let Some(ex) = exports() {
        ex.draw_text_utf8(text, x, y, size, rgba, align);
    }
}

pub fn create_texture(path: &str) -> i32 {
    let Some(ex) = exports() else { return -1 };
    let Ok(cstr) = CString::new(path) else { return -1 };
    unsafe { (ex.create_texture)(cstr.as_ptr()) }
}

pub fn draw_image(texture: i32, x: f32, y: f32, w: f32, h: f32, opacity: f32) {
    if let Some(ex) = exports() {
        unsafe { (ex.draw_image)(texture, x, y, w, h, opacity) };
    }
}

pub fn show_notification(text: &str) {
    if let Some(ex) = exports() {
        ex.notify(text);
    }
}

pub fn log_line(text: &str) {
    if let Some(ex) = exports() {
        ex.log(text);
    }
}

pub fn block_game_input(flags: u32) {
    if let Some(ex) = exports() {
        unsafe { (ex.block_game_input)(flags) };
    }
}

pub fn register_keyboard_handler(handler: KeyboardHandlerFn) {
    if let Some(ex) = exports() {
        unsafe { (ex.keyboard_handler_register)(handler) };
    }
}

pub fn unregister_keyboard_handler(handler: KeyboardHandlerFn) {
    if let Some(ex) = exports() {
        unsafe { (ex.keyboard_handler_unregister)(handler) };
    }
}

/// Spawns an object from a 64-bit model key (`spawnObject`). Must run inside a game script fiber.
pub fn spawn_object(model_key: ModelKey, pos: Vector3) -> Option<Object> {
    let ex = exports()?;
    let mut out = Object::NONE;
    let ok = unsafe { (ex.spawn_object)(model_key, pos, &mut out) };
    (ok != 0 && out.is_valid()).then_some(out)
}

/// Spawns a vehicle from a 64-bit model key (`spawnVehicle`). Must run inside a game script fiber.
pub fn spawn_vehicle(model_key: ModelKey, pos: Vector3, heading_rad: f32) -> Option<Vehicle> {
    let ex = exports()?;
    let mut out = Vehicle::NONE;
    let ok = unsafe { (ex.spawn_vehicle)(model_key, pos, heading_rad, &mut out) };
    (ok != 0 && out.is_valid()).then_some(out)
}

/// Spawns a ped from a 64-bit model key (`spawnPed`). Must run inside a game script fiber.
pub fn spawn_ped(model_key: ModelKey, pos: Vector3, heading_rad: f32) -> Option<Ped> {
    let ex = exports()?;
    let mut out = Ped::NONE;
    let ok = unsafe { (ex.spawn_ped)(model_key, pos, heading_rad, &mut out) };
    (ok != 0 && out.is_valid()).then_some(out)
}

pub fn game_version() -> u32 {
    exports().map(|ex| ex.game_version()).unwrap_or(0)
}

pub fn hook_version() -> u32 {
    exports().map(|ex| ex.hook_version()).unwrap_or(0)
}

pub fn game_base() -> usize {
    exports().map(|ex| ex.game_base()).unwrap_or(0)
}
