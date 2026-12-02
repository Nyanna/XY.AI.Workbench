use crate::t::cpu_step_closer::CpuStepCloser;
use crate::t::index_store::IndexStore;
use std::sync::Arc;

/// Runner of a `scorer:<index>` resource: Similarity and TopK over `store`.
pub(crate) struct ScoreRunner {
    pub(crate) store: Arc<IndexStore>,
    pub(crate) closer: CpuStepCloser,
}
