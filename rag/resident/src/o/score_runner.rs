use crate::g::index_store::IndexStore;
use crate::n::step_closer::StepCloser;
use std::sync::Arc;

/// Runner of a `scorer:<index>` resource: Similarity and TopK over `store`.
pub(crate) struct ScoreRunner {
    pub(crate) store: Arc<IndexStore>,
    pub(crate) closer: StepCloser,
}
