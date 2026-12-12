//! Game events from polling: call [`Watcher::poll`] once per tick and handle what changed.
//!
//! The game offers no event callbacks to mods yet, so the watcher compares this tick's state with the last
//! one. [`Watcher::step`] is the pure part (tested); [`Watcher::poll`] reads the state with natives.

use crate::easy::Player;
use crate::natives::{entity, ped};
use crate::types::{Entity, Ped, Vehicle};

/// Something that changed since the last poll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The player got into a vehicle.
    EnteredVehicle(Vehicle),
    /// The player left a vehicle.
    LeftVehicle(Vehicle),
    /// The player's health dropped by this much.
    Hurt(i32),
    PlayerDied,
    PlayerRespawned,
    /// The ped the player controls changed (model swap, respawn as another ped).
    PedChanged(Ped),
    /// A watched entity died.
    Died(Entity),
    /// A watched entity no longer exists.
    Gone(Entity),
}

/// The state one poll reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub ped: Ped,
    pub alive: bool,
    pub health: i32,
    pub vehicle: Option<Vehicle>,
    /// (entity, exists, alive) for every watched entity.
    pub watched: Vec<(Entity, bool, bool)>,
}

/// Turns state changes into [`Event`]s.
#[derive(Debug, Default)]
pub struct Watcher {
    last: Option<Snapshot>,
    watch: Vec<Entity>,
}

impl Watcher {
    pub fn new() -> Watcher {
        Watcher::default()
    }

    /// Reports [`Event::Died`] / [`Event::Gone`] for `e` (once; it is then dropped).
    pub fn watch(&mut self, e: Entity) {
        if !self.watch.contains(&e) {
            self.watch.push(e);
        }
    }

    pub fn unwatch(&mut self, e: Entity) {
        self.watch.retain(|w| *w != e);
    }

    pub fn watched(&self) -> &[Entity] {
        &self.watch
    }

    /// Reads the state with natives and returns what changed. No events on the first poll.
    pub fn poll(&mut self) -> Vec<Event> {
        let Some(me) = Player::me() else {
            return Vec::new();
        };
        let p = me.ped();
        let snap = Snapshot {
            ped: p,
            alive: !ped::is_ped_dead_or_dying(p, true),
            health: entity::get_entity_health(p),
            vehicle: me.vehicle(),
            watched: self
                .watch
                .iter()
                .map(|e| {
                    let exists = entity::does_entity_exist(*e);
                    (*e, exists, exists && !entity::is_entity_dead(*e))
                })
                .collect(),
        };
        self.step(snap)
    }

    /// Compares `now` with the last snapshot.
    pub fn step(&mut self, now: Snapshot) -> Vec<Event> {
        let mut out = Vec::new();
        for (e, exists, alive) in &now.watched {
            if !exists {
                out.push(Event::Gone(*e));
            } else if !alive {
                out.push(Event::Died(*e));
            }
        }
        let ended: Vec<Entity> = out
            .iter()
            .filter_map(|ev| match ev {
                Event::Died(e) | Event::Gone(e) => Some(*e),
                _ => None,
            })
            .collect();
        self.watch.retain(|w| !ended.contains(w));
        if let Some(last) = self.last.take() {
            if now.ped != last.ped {
                out.push(Event::PedChanged(now.ped));
            } else if now.alive && now.health < last.health {
                out.push(Event::Hurt(last.health - now.health));
            }
            match (last.alive, now.alive) {
                (true, false) => out.push(Event::PlayerDied),
                (false, true) => out.push(Event::PlayerRespawned),
                _ => {}
            }
            if last.vehicle != now.vehicle {
                if let Some(v) = last.vehicle {
                    out.push(Event::LeftVehicle(v));
                }
                if let Some(v) = now.vehicle {
                    out.push(Event::EnteredVehicle(v));
                }
            }
        }
        self.last = Some(now);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(ped: u64, alive: bool, health: i32, veh: Option<u64>) -> Snapshot {
        Snapshot {
            ped: Entity::from_cells(ped, 1),
            alive,
            health,
            vehicle: veh.map(|v| Entity::from_cells(v, 2)),
            watched: Vec::new(),
        }
    }

    #[test]
    fn first_poll_is_quiet_then_changes_show() {
        let mut w = Watcher::new();
        assert!(w.step(snap(1, true, 200, None)).is_empty());
        assert_eq!(
            w.step(snap(1, true, 150, Some(7))),
            vec![
                Event::Hurt(50),
                Event::EnteredVehicle(Entity::from_cells(7, 2))
            ]
        );
        assert_eq!(
            w.step(snap(1, false, 0, None)),
            vec![
                Event::PlayerDied,
                Event::LeftVehicle(Entity::from_cells(7, 2))
            ]
        );
        assert_eq!(
            w.step(snap(1, true, 200, None)),
            vec![Event::PlayerRespawned]
        );
    }

    #[test]
    fn a_new_ped_is_not_a_hurt() {
        let mut w = Watcher::new();
        w.step(snap(1, true, 200, None));
        assert_eq!(
            w.step(snap(9, true, 100, None)),
            vec![Event::PedChanged(Entity::from_cells(9, 1))]
        );
    }

    #[test]
    fn watched_entities_report_once() {
        let mut w = Watcher::new();
        let (a, b) = (Entity::from_cells(5, 5), Entity::from_cells(6, 6));
        w.watch(a);
        w.watch(b);
        w.watch(a);
        let mut s = snap(1, true, 200, None);
        s.watched = vec![(a, true, false), (b, false, false)];
        assert_eq!(w.step(s), vec![Event::Died(a), Event::Gone(b)]);
        assert!(w.watched().is_empty());
    }
}
