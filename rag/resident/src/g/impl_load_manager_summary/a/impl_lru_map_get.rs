use crate::b::lru_map::LruMap;
use crate::a::slot_load_strategy::SlotLoadStrategy;
use std::cmp::Eq;
use std::hash::Hash;
use std::marker::Copy;
use std::option::Option;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn get(&self, key: &K) -> Option<&V> {
        self.slots.get(key).map(|s| &s.value)
    }
}
