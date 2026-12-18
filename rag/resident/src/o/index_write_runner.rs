use crate::g::index_store::IndexStore;
use crate::n::step_closer::StepCloser;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;
use crate::a::index_id::IndexId;
use crate::d::index::Index;
/// Runner of an `index:<index>` resource: IndexWrite into `store`.
pub(crate) struct IndexWriteRunner {
    pub(crate) store: Arc<dyn Index>,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) closer: StepCloser,
    /// Row width of the stored vectors.
    pub(crate) dimension: usize,
}
