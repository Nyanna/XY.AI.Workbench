use crate::b::lru_map::LruMap;
use std::cmp::Eq;
use std::hash::Hash;
use std::marker::Copy;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn next_tick(&mut self) -> u64 {
        self.clock = self.clock.wrapping_add(1);
        self.clock
    }
}
