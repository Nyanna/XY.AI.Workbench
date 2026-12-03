use crate::t::index_store::IndexStore;
use std::sync::Arc;
use crate::t::step_closer::StepCloser;
/// Runner of a `scorer:<index>` resource: Similarity and TopK over `store`.
pub(crate) struct ScoreRunner {
    pub(crate) store: Arc<IndexStore>,
    pub(crate) closer: StepCloser,
}
