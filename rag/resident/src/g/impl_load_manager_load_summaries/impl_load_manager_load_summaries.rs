use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
use crate::b::lru_map::LruMap;
use crate::a::node_id::NodeId;
use crate::a::shared_bytes::SharedBytes;
use crate::c::state_load_strategy::StateLoadStrategy;
use crate::b::summary_index::SummaryIndex;
use log::debug;
use std::collections::HashSet;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl LoadManager {
    /// Loads missing summaries without holding the lock across index calls.
    /// Returns the number of newly loaded summaries; stops at the first error.
    pub(crate) fn load_summaries(&self, nodes: &[NodeId]) -> Result<usize, IndexError> {
        let missing: Vec<NodeId> = {
            let st = self.lock();
            let mut seen = HashSet::new();
            nodes
                .iter()
                .copied()
                .filter(|n| !st.summaries.contains(n) && seen.insert(*n))
                .collect()
        };
        let mut loaded = 0usize;
        for node in missing {
            let summary = self.index.summary(node)?;
            let bytes = summary_bytes(&summary);
            if self.lock().summaries.insert_if_absent(node, summary, bytes) {
                log::debug!("summary loaded: node={} bytes={}", node.0, bytes);
                loaded += 1;
            }
        }
        Ok(loaded)
    }
}

pub(crate) const SUMMARY_OVERHEAD_BYTES: u64 = 24;

pub(crate) fn summary_bytes(summary: &SummaryIndex) -> u64 {
    (summary.centroid.len() as u64).saturating_add(SUMMARY_OVERHEAD_BYTES)
}
