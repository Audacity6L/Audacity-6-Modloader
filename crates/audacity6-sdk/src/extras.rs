//! World helpers mods kept writing themselves (from A6-VCPD and Kerosene's research, build 1.0.2.1).

use crate::easy::Player;
use crate::natives::{entity, ped, vehicle};
use crate::runtime::{invoke, push_arg};
use crate::types::{Entity, Ped, Vector3, Vehicle};

const NATIVE_GET_PED_NEARBY_PEDS: u64 = 0x8173_B594_DC07_0A03;
const NATIVE_GET_PED_NEARBY_VEHICLES: u64 = 0x05DE_F27D_3007_9634;
const NATIVE_SIREN_ON: u64 = 0x1B91_07B9_A2DD_FF65;
const NEARBY_MAX: u64 = 512;

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn ReadProcessMemory(
        process: isize,
        base: usize,
        buf: *mut u8,
        size: usize,
        read: *mut usize,
    ) -> i32;
}

/// Reads `len` bytes of this process at `addr`; `None` where the memory is not readable (never faults).
pub fn read_bytes(addr: usize, len: usize) -> Option<Vec<u8>> {
    if !(0x1_0000..0x7FFF_FFFF_0000).contains(&addr) || addr.checked_add(len)? >= 0x7FFF_FFFF_0000 {
        return None;
    }
    #[cfg(windows)]
    {
        let mut buf = vec![0u8; len];
        let mut got = 0usize;
        // SAFETY: -1 is the current-process pseudo handle; a failed read is reported, it does not fault.
        let ok = unsafe { ReadProcessMemory(-1, addr, buf.as_mut_ptr(), len, &mut got) };
        (ok != 0 && got == len).then_some(buf)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Reader of memory, so [`parse_managed_array`] can be tested without the game.
pub type Mem<'a> = &'a dyn Fn(u64, usize) -> Option<Vec<u8>>;

/// The entities of a managed array as `GET_PED_NEARBY_PEDS`/`VEHICLES` fill it (Kerosene `scanManaged`):
/// count at +0x10, 16-byte handles from +0x28. Empty handles are skipped.
pub fn parse_managed_array(m: Mem, arr: u64) -> Option<Vec<Entity>> {
    let head = m(arr, 0x30)?;
    let count = u64::from_le_bytes(head[0x10..0x18].try_into().ok()?);
    if count > NEARBY_MAX {
        return None;
    }
    let raw = m(arr + 0x28, usize::try_from(count).ok()? * 16)?;
    Some(
        raw.as_chunks::<16>()
            .0
            .iter()
            .map(|c| {
                let a = u64::from_le_bytes(c[..8].try_into().unwrap_or_default());
                let b = u64::from_le_bytes(c[8..].try_into().unwrap_or_default());
                Entity::from_cells(a, b)
            })
            .filter(|e| e.a != 0 || e.b != 0)
            .collect(),
    )
}

fn real_mem(p: u64, n: usize) -> Option<Vec<u8>> {
    read_bytes(usize::try_from(p).ok()?, n)
}

fn nearby(native: u64, with_max: bool) -> Vec<Entity> {
    let Some(me) = Player::me() else {
        return Vec::new();
    };
    let you = me.ped();
    #[repr(C, align(16))]
    struct Buf([u64; 8]);
    let mut buf = Buf([0; 8]);
    let addr = buf.0.as_mut_ptr() as u64;
    invoke::<()>(native, |a| {
        push_arg(a, &you);
        push_arg(a, &addr);
        if with_max {
            push_arg(a, &-1i32);
        }
    });
    parse_managed_array(&real_mem, buf.0[0]).unwrap_or_default()
}

fn flat(a: Vector3, b: Vector3) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn nearest(list: Vec<Entity>, radius: f32, max: usize) -> Vec<Entity> {
    let Some(here) = Player::me().map(Player::pos) else {
        return Vec::new();
    };
    let mut out: Vec<(f32, Entity)> = list
        .into_iter()
        .map(|e| (flat(entity::get_entity_coords(e, false), here), e))
        .filter(|(d, _)| *d <= radius)
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().take(max).map(|(_, e)| e).collect()
}

/// Living non-player peds the game counts as near you, within `radius` (flat distance), nearest first.
pub fn nearby_peds(radius: f32, max: usize) -> Vec<Ped> {
    let list = nearby(NATIVE_GET_PED_NEARBY_PEDS, true)
        .into_iter()
        .filter(|p| {
            entity::does_entity_exist(*p)
                && entity::is_entity_a_ped(*p)
                && !ped::is_ped_a_player(*p)
                && !entity::is_entity_dead(*p)
        })
        .collect();
    nearest(list, radius, max)
}

/// Vehicles the game counts as near you, police cars included (`GET_CLOSEST_VEHICLE` leaves those out),
/// within `radius`, nearest first.
pub fn nearby_vehicles(radius: f32, max: usize) -> Vec<Vehicle> {
    let list = nearby(NATIVE_GET_PED_NEARBY_VEHICLES, false)
        .into_iter()
        .filter(|v| entity::does_entity_exist(*v) && entity::is_entity_a_vehicle(*v))
        .collect();
    nearest(list, radius, max)
}

/// The vehicle `p` sits in or is getting into (`GET_VEHICLE_PED_IS_IN` is not in this build).
pub fn vehicle_of(p: Ped) -> Option<Vehicle> {
    let v = ped::get_vehicle_ped_is_using(p, false);
    entity::does_entity_exist(v).then_some(v)
}

/// Emergency lights and siren of `v`; `muted` keeps the lights without the sound
/// (vicenativeels: `0x1B9107B9A2DDFF65` after `SET_VEHICLE_HAS_MUTED_SIRENS`).
pub fn siren(v: Vehicle, on: bool, muted: bool) {
    if !entity::does_entity_exist(v) {
        return;
    }
    vehicle::set_vehicle_has_muted_sirens(v, muted);
    invoke::<()>(NATIVE_SIREN_ON, |a| {
        push_arg(a, &v);
        push_arg(a, &on);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn managed_array_reads_count_and_skips_empty_handles() {
        let arr = 0x1000u64;
        let mut b = [0u8; 0x28 + 3 * 16];
        b[0x10..0x18].copy_from_slice(&3u64.to_le_bytes());
        for (i, (a, h)) in [(0x11u64, 0x22u64), (0, 0), (0x33, 0x44)]
            .iter()
            .enumerate()
        {
            let o = 0x28 + i * 16;
            b[o..o + 8].copy_from_slice(&a.to_le_bytes());
            b[o + 8..o + 16].copy_from_slice(&h.to_le_bytes());
        }
        let mem = move |p: u64, n: usize| {
            let o = usize::try_from(p.checked_sub(arr)?).ok()?;
            b.get(o..o + n).map(<[u8]>::to_vec)
        };
        let got = parse_managed_array(&mem, arr).unwrap();
        assert_eq!(
            got,
            vec![
                Entity::from_cells(0x11, 0x22),
                Entity::from_cells(0x33, 0x44)
            ]
        );
    }

    #[test]
    fn absurd_counts_and_unreadable_memory_give_none() {
        let mut b = [0u8; 0x30];
        b[0x10..0x18].copy_from_slice(&100_000u64.to_le_bytes());
        let mem = move |p: u64, n: usize| b.get(p as usize..p as usize + n).map(<[u8]>::to_vec);
        assert!(parse_managed_array(&mem, 0).is_none());
        assert!(parse_managed_array(&|_, _| None, 0).is_none());
    }
}
