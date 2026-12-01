use crate::e::load_manager::LoadManager;
use crate::b::lru_map::LruMap;
use crate::a::node_id::NodeId;
use crate::c::state_load_strategy::StateLoadStrategy;
use crate::b::summary_index::SummaryIndex;
use std::option::Option;

impl LoadManager {
    pub(crate) fn summary(&self, node: NodeId) -> Option<SummaryIndex> {
        self.lock().summaries.get(&node).cloned()
    }
}
