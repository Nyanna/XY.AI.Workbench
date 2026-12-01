use crate::e::load_manager::LoadManager;
use crate::b::lru_map::LruMap;
use crate::a::node_id::NodeId;
use crate::c::state_load_strategy::StateLoadStrategy;
use crate::b::summary_index::SummaryIndex;
use log::debug;
use std::option::Option::Some;

impl LoadManager {
    /// Frees at least `bytes` where possible: vector segments first (LRU), then summaries (LRU).
    pub(crate) fn evict(&self, bytes: u64) -> u64 {
        let mut freed = 0u64;
        if bytes == 0 {
            return freed;
        }
        let mut st = self.lock();
        while freed < bytes {
            if let Some((segment, b)) = st.segments.pop_oldest() {
                log::debug!("segment evicted: segment={} bytes={}", segment, b);
                freed = freed.saturating_add(b);
            } else if let Some((node, b)) = st.summaries.pop_oldest() {
                log::debug!("summary evicted: node={} bytes={}", node.0, b);
                freed = freed.saturating_add(b);
            } else {
                break;
            }
        }
        freed
    }
}
