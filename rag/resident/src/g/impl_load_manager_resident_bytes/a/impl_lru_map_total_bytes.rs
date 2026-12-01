use crate::b::lru_map::LruMap;
use crate::a::slot_load_strategy::SlotLoadStrategy;
use std::cmp::Eq;
use std::hash::Hash;
use std::iter::Iterator;
use std::marker::Copy;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn total_bytes(&self) -> u64 {
        self.slots.values().fold(0u64, |acc, s| acc.saturating_add(s.bytes))
    }
}
