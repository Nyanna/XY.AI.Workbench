use crate::b::lru_map::LruMap;
use crate::a::slot_load_strategy::SlotLoadStrategy;
use std::cmp::Eq;
use std::hash::Hash;
use std::marker::Copy;
use std::option::Option::Some;
use std::option::Option;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn pop_oldest(&mut self) -> Option<(K, u64)> {
        let (_, key) = self.order.pop_first()?;
        let slot = self.slots.remove(&key)?;
        Some((key, slot.bytes))
    }
}
