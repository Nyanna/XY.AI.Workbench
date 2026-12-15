use crate::e::load_manager::LoadManager;
use crate::b::lru_map::LruMap;
use crate::a::node_id::NodeId;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::c::state_load_strategy::StateLoadStrategy;
use crate::b::summary_index::SummaryIndex;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy::Segment;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy::NotLoaded;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy::Vector;

impl LoadManager {
    pub(crate) fn tier(&self, r: ResidentLoadStrategy) -> TierLoadStrategy {
        let st = self.lock();
        match r {
            ResidentLoadStrategy::Summary(node) if st.summaries.contains(&node) => TierLoadStrategy::Summary,
            Segment(segment) if st.segments.contains(&segment) => {
                Vector
            }
            _ => NotLoaded,
        }
    }
}
