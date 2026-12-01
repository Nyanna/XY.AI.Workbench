use crate::b::lru_map::LruMap;
use crate::a::slot_load_strategy::SlotLoadStrategy;
use std::cmp::Eq;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::hash::Hash;
use std::marker::Copy;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn new() -> Self {
        Self {
            slots: HashMap::new(),
            order: BTreeMap::new(),
            clock: 0,
        }
    }
}
