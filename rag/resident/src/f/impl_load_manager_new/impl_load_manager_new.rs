use crate::a::geometry_load_strategy::GeometryLoadStrategy;
use crate::d::index::Index;
use crate::e::load_manager::LoadManager;
use crate::a::load_policy::LoadPolicy;
use crate::b::lru_map::LruMap;
use crate::a::node_id::NodeId;
use crate::c::state_load_strategy::StateLoadStrategy;
use crate::b::summary_index::SummaryIndex;
use std::sync::Arc;
use std::sync::Mutex;

impl LoadManager {
    pub(crate) fn new(
        index: Arc<dyn Index>,
        geometry: Arc<dyn GeometryLoadStrategy>,
        policy: LoadPolicy,
    ) -> Self {
        Self {
            index,
            geometry,
            policy,
            state: Mutex::new(StateLoadStrategy {
                summaries: LruMap::new(),
                segments: LruMap::new(),
            }),
        }
    }
}
