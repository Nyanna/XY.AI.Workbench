use crate::b::lru_map::LruMap;
use crate::a::slot_load_strategy::SlotLoadStrategy;
use std::cmp::Eq;
use std::hash::Hash;
use std::marker::Copy;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn contains(&self, key: &K) -> bool {
        self.slots.contains_key(key)
    }
}
