//! Tick-driven timers. Natives belong on the game thread, so instead of OS threads a mod calls
//! [`Timers::tick`] once per tick with the frame time and gets the ids that fired.

/// A set of one-shot and repeating timers keyed by `K`.
#[derive(Debug)]
pub struct Timers<K> {
    list: Vec<(K, f32, Option<f32>)>,
}

impl<K> Default for Timers<K> {
    fn default() -> Self {
        Timers { list: Vec::new() }
    }
}

impl<K: Clone + PartialEq> Timers<K> {
    pub fn new() -> Self {
        Timers::default()
    }

    /// Fires once after `secs`; replaces a timer with the same id.
    pub fn after(&mut self, id: K, secs: f32) {
        self.cancel(&id);
        self.list.push((id, secs.max(0.0), None));
    }

    /// Fires every `secs` (first after `secs`); replaces a timer with the same id.
    pub fn every(&mut self, id: K, secs: f32) {
        self.cancel(&id);
        let s = secs.max(0.001);
        self.list.push((id, s, Some(s)));
    }

    pub fn cancel(&mut self, id: &K) {
        self.list.retain(|(k, _, _)| k != id);
    }

    pub fn is_set(&self, id: &K) -> bool {
        self.list.iter().any(|(k, _, _)| k == id)
    }

    /// Seconds until `id` fires.
    pub fn left(&self, id: &K) -> Option<f32> {
        self.list
            .iter()
            .find(|(k, _, _)| k == id)
            .map(|(_, l, _)| *l)
    }

    /// Advances all timers by `dt` seconds; returns the ids that fired, in the order they were set.
    pub fn tick(&mut self, dt: f32) -> Vec<K> {
        let mut fired = Vec::new();
        self.list.retain_mut(|(k, left, every)| {
            *left -= dt;
            if *left > 0.0 {
                return true;
            }
            fired.push(k.clone());
            match every {
                Some(e) => {
                    *left += *e;
                    if *left <= 0.0 {
                        *left = *e;
                    }
                    true
                }
                None => false,
            }
        });
        fired
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_shot_fires_once() {
        let mut t = Timers::new();
        t.after("a", 1.0);
        assert!(t.tick(0.5).is_empty());
        assert_eq!(t.tick(0.6), vec!["a"]);
        assert!(t.tick(5.0).is_empty() && !t.is_set(&"a"));
    }

    #[test]
    fn repeating_keeps_its_rhythm() {
        let mut t = Timers::new();
        t.every(1u8, 2.0);
        assert!(t.tick(1.5).is_empty());
        assert_eq!(t.tick(1.0), vec![1]);
        assert!((t.left(&1).unwrap() - 1.5).abs() < 1e-4);
        t.cancel(&1);
        assert!(t.tick(10.0).is_empty());
    }
}
