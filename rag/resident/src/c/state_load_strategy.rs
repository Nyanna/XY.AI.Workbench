use crate::b::lru_map::LruMap;
use crate::a::node_id::NodeId;
use crate::b::summary_index::SummaryIndex;

pub(crate) struct StateLoadStrategy {
    pub(crate) summaries: LruMap<NodeId, SummaryIndex>,
    pub(crate) segments: LruMap<u64, ()>,
}
