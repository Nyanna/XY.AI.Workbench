use crate::g::index_store::IndexStore;
use crate::n::step_closer::StepCloser;
use std::sync::Arc;
use crate::a::index_id::IndexId;
use crate::d::index::Index;
/// Runner of a `scorer:<index>` resource: Similarity and TopK over `store`.
pub(crate) struct ScoreRunner {
    pub(crate) store: Arc<dyn Index>,
    pub(crate) closer: StepCloser,
}
