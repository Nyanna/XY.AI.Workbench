use crate::g::index_store::IndexStore;
use crate::n::step_closer::StepCloser;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;

/// Runner of an `index:<index>` resource: IndexWrite into `store`.
pub(crate) struct IndexWriteRunner {
    pub(crate) store: Arc<IndexStore>,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) closer: StepCloser,
    /// Row width of the stored vectors.
    pub(crate) dimension: usize,
}
