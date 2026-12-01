use crate::b::lru_map::LruMap;
use crate::a::slot_load_strategy::SlotLoadStrategy;
use std::cmp::Eq;
use std::hash::Hash;
use std::marker::Copy;
use std::option::Option::None;
use std::option::Option::Some;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn touch(&mut self, key: &K) -> bool {
        let tick = self.next_tick();
        match self.slots.get_mut(key) {
            Some(slot) => {
                self.order.remove(&slot.tick);
                slot.tick = tick;
                self.order.insert(tick, *key);
                true
            }
            None => false,
        }
    }
}
