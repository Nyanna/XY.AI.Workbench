use crate::b::device_counters::DeviceCounters;
use crate::g::index_store::IndexStore;
use crate::a::model_id::ModelId;
use crate::p::resident_core::a::resident_engine::ResidentEngine;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;
use std::vec::Vec;

/// Started resident engine with its open indexes. Dropping it shuts the engine down first and
/// releases the indexes afterwards without saving them.
pub(crate) struct ResidentCore {
    pub(crate) engine: ResidentEngine,
    /// Sorted by name.
    pub(crate) indexes: Vec<Arc<IndexStore>>,
    pub(crate) counters: Arc<DeviceCounters>,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) model: ModelId,
    pub(crate) dimension: usize,
}
