use crate::e::load_manager::LoadManager;
use crate::b::lru_map::LruMap;
use crate::a::node_id::NodeId;
use crate::c::state_load_strategy::StateLoadStrategy;
use crate::b::summary_index::SummaryIndex;

impl LoadManager {
    pub(crate) fn resident_bytes(&self) -> u64 {
        let st = self.lock();
        st.segments.total_bytes().saturating_add(st.summaries.total_bytes())
    }
}
