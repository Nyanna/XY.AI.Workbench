use crate::a::slot_load_strategy::SlotLoadStrategy;
use std::collections::BTreeMap;
use std::collections::HashMap;

/// Map with least-recently-used ordering.
pub(crate) struct LruMap<K, V> {
    pub(crate) slots: HashMap<K, SlotLoadStrategy<V>>,
    pub(crate) order: BTreeMap<u64, K>,
    pub(crate) clock: u64,
}
