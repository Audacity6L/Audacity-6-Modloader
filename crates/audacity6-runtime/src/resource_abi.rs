//! Stable C-ABI contract between `audacity6-server` and dynamically loaded Rust resource DLLs.

use std::ffi::{c_char, c_void};

/// Function pointer signature exported by every dynamic server resource (`audacity6_resource_start`).
pub type ResourceStartFn = unsafe extern "C" fn(host: *const ResourceHostApi) -> i32;
/// Optional stop hook exported by dynamic server resources (`audacity6_resource_stop`).
pub type ResourceStopFn = unsafe extern "C" fn();

/// Host callbacks handed by `audacity6-server` into loaded resource DLLs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceHostApi {
    pub abi_version: u32,
    pub user_data: *mut c_void,
    pub log_info: unsafe extern "C" fn(user_data: *mut c_void, msg: *const c_char),
    pub spawn_vehicle: unsafe extern "C" fn(
        user_data: *mut c_void,
        model_key: u64,
        x: f32,
        y: f32,
        z: f32,
        heading: f32,
        bucket: u32,
    ) -> u64,
    pub spawn_ped: unsafe extern "C" fn(
        user_data: *mut c_void,
        model_key: u64,
        x: f32,
        y: f32,
        z: f32,
        heading: f32,
        bucket: u32,
    ) -> u64,
    pub delete_entity: unsafe extern "C" fn(user_data: *mut c_void, net_id: u64) -> i32,
    pub set_world_time: unsafe extern "C" fn(user_data: *mut c_void, hour: u8, minute: u8, second: u8, frozen: i32),
    pub set_weather: unsafe extern "C" fn(user_data: *mut c_void, weather_name: *const c_char),
}

pub const RESOURCE_ABI_VERSION: u32 = 1;
