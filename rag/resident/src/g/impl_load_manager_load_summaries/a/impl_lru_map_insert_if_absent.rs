use crate::b::lru_map::LruMap;
use std::cmp::Eq;
use std::hash::Hash;
use std::marker::Copy;

impl<K: Copy + Eq + Hash, V> LruMap<K, V> {
    pub(crate) fn insert_if_absent(&mut self, key: K, value: V, bytes: u64) -> bool {
        if self.contains(&key) {
            return false;
        }
        self.insert(key, value, bytes);
        true
    }
}
