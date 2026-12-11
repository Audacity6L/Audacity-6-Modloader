//! O(1) spatial hash grid and routing buckets for zero-lag 30–100+ player worlds.
//!
//! Entities across a huge map (e.g. 20 km × 20 km) are bucketed into fixed
//! `(routing_bucket, cell_x, cell_y)` cells so per-player Area-of-Interest (AOI)
//! queries scale with local density rather than total server population.

use std::collections::HashMap;
use audacity6_types::Vector3;

/// Isolated virtual world / dimension (`SetPlayerRoutingBucket` / `SetEntityRoutingBucket`).
///
/// Bucket `0` is the default shared main world. Custom buckets (`1..`) isolate
/// apartments, heist interiors, race lobbies, or private instances with zero cross-sync.
pub type RoutingBucket = u32;

/// Unique server-authoritative entity network identifier (`NetId`).
///
/// Unlike local GTA VI `Entity` handles (which differ per client), `NetId` is
/// stable across the server and every connected client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct NetId(pub u64);

impl NetId {
    pub const INVALID: Self = Self(0);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct CellKey {
    bucket: RoutingBucket,
    cx: i32,
    cy: i32,
}

/// Fast 2D spatial hash grid partitioning entities by `(RoutingBucket, cell_x, cell_y)`.
pub struct SpatialGrid {
    cell_size: f32,
    inv_cell_size: f32,
    cells: HashMap<CellKey, Vec<NetId>>,
    locations: HashMap<NetId, CellKey>,
}

impl SpatialGrid {
    /// Creates a spatial grid with `cell_size` world units (e.g. `250.0` meters).
    pub fn new(cell_size: f32) -> Self {
        let safe_size = cell_size.max(16.0);
        Self {
            cell_size: safe_size,
            inv_cell_size: 1.0 / safe_size,
            cells: HashMap::with_capacity(512),
            locations: HashMap::with_capacity(2048),
        }
    }

    #[inline]
    fn cell_key(&self, bucket: RoutingBucket, pos: Vector3) -> CellKey {
        CellKey {
            bucket,
            cx: (pos.x * self.inv_cell_size).floor() as i32,
            cy: (pos.y * self.inv_cell_size).floor() as i32,
        }
    }

    /// Inserts or moves `id` to `(bucket, pos)` in O(1) amortized time.
    pub fn upsert(&mut self, id: NetId, bucket: RoutingBucket, pos: Vector3) {
        let new_key = self.cell_key(bucket, pos);
        if let Some(&old_key) = self.locations.get(&id) {
            if old_key == new_key {
                return;
            }
            if let Some(vec) = self.cells.get_mut(&old_key) {
                if let Some(idx) = vec.iter().position(|&x| x == id) {
                    vec.swap_remove(idx);
                }
                if vec.is_empty() {
                    self.cells.remove(&old_key);
                }
            }
        }
        self.cells.entry(new_key).or_default().push(id);
        self.locations.insert(id, new_key);
    }

    /// Removes `id` from the spatial grid.
    pub fn remove(&mut self, id: NetId) {
        if let Some(key) = self.locations.remove(&id) {
            if let Some(vec) = self.cells.get_mut(&key) {
                if let Some(idx) = vec.iter().position(|&x| x == id) {
                    vec.swap_remove(idx);
                }
                if vec.is_empty() {
                    self.cells.remove(&key);
                }
            }
        }
    }

    /// Appends all candidate `NetId`s in `bucket` within `radius` of `center` into `out`.
    ///
    /// Reuses `out` across frames to avoid heap allocations in the server tick loop.
    pub fn query_candidates(&self, bucket: RoutingBucket, center: Vector3, radius: f32, out: &mut Vec<NetId>) {
        out.clear();
        let r_cells = (radius * self.inv_cell_size).ceil().max(1.0) as i32;
        let center_key = self.cell_key(bucket, center);
        for dx in -r_cells..=r_cells {
            for dy in -r_cells..=r_cells {
                let key = CellKey {
                    bucket,
                    cx: center_key.cx + dx,
                    cy: center_key.cy + dy,
                };
                if let Some(list) = self.cells.get(&key) {
                    out.extend_from_slice(list);
                }
            }
        }
    }

    /// Returns the number of tracked entities in the grid.
    pub fn len(&self) -> usize {
        self.locations.len()
    }

    /// Returns `true` if the grid contains no entities.
    pub fn is_empty(&self) -> bool {
        self.locations.is_empty()
    }

    /// Returns the configured cell size in world units.
    pub fn cell_size(&self) -> f32 {
        self.cell_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use audacity6_types::vec3;

    #[test]
    fn spatial_grid_filters_by_distance_and_bucket() {
        let mut grid = SpatialGrid::new(250.0);
        grid.upsert(NetId(1), 0, vec3(10.0, 20.0, 0.0));
        grid.upsert(NetId(2), 0, vec3(5000.0, -4000.0, 0.0));
        grid.upsert(NetId(3), 7, vec3(12.0, 22.0, 0.0));

        let mut out = Vec::new();
        grid.query_candidates(0, vec3(0.0, 0.0, 0.0), 350.0, &mut out);
        assert_eq!(out, vec![NetId(1)]);

        grid.query_candidates(7, vec3(0.0, 0.0, 0.0), 350.0, &mut out);
        assert_eq!(out, vec![NetId(3)]);
    }
}
