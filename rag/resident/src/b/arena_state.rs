use crate::a::generation::Generation;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::default::Default;

#[derive(Default)]
pub(crate) struct ArenaState {
    /// offset -> (len, generation) of live regions.
    pub(crate) live: BTreeMap<u64, (u64, Generation)>,
    /// (offset, len) -> last assigned generation; never forgotten.
    pub(crate) last_gen: HashMap<(u64, u64), Generation>,
    pub(crate) live_bytes: u64,
    pub(crate) inject: u32,
}
