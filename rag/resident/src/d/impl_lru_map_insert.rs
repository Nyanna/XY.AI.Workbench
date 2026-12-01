use crate::b::lru_map::LruMap;
use crate::a::slot_load_strategy::SlotLoadStrategy;
use std::cmp::Eq;
use std::hash::Hash;
use std::marker::Copy;
use std::option::Option::Some;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn insert(&mut self, key: K, value: V, bytes: u64) {
        if let Some(old) = self.slots.remove(&key) {
            self.order.remove(&old.tick);
        }
        let tick = self.next_tick();
        self.order.insert(tick, key);
        self.slots.insert(key, SlotLoadStrategy { value, bytes, tick });
    }
}
