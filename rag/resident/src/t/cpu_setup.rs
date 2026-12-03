use crate::a::model_id::ModelId;
use crate::k::impl_cpu_subengine_register_model::a::model_setup::ModelSetup;
use crate::t::device_counters::DeviceCounters;
use crate::t::index_store::IndexStore;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;
use std::vec::Vec;
/// Configuration of the resident CPU sub-engine handle.
pub(crate) struct CpuSetup {
    pub(crate) cores: usize,
    pub(crate) lanes_per_core: usize,
    /// Upper bound of rows × padded sequence length of one encoder batch.
    pub(crate) token_budget: usize,
    /// Tokenization tasks per batch.
    pub(crate) tokenize_batch: usize,
    pub(crate) model: ModelId,
    pub(crate) setup: ModelSetup,
    /// Whether the CPU encodes; off when a GPU encodes alone.
    pub(crate) encode: bool,
    /// Indexes the CPU writes and scores.
    pub(crate) indexes: Vec<Arc<IndexStore>>,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) counters: Arc<DeviceCounters>,
}
