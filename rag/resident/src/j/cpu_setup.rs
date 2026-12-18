use crate::b::device_counters::DeviceCounters;
use crate::g::index_store::IndexStore;
use crate::a::model_id::ModelId;
use crate::d::model_setup::ModelSetup;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::index_id::IndexId;
use crate::d::index::Index;
/// Configuration of the resident CPU sub-engine handle.
pub(crate) struct CpuSetup {
    /// Upper bound of rows × padded sequence length of one encoder batch.
    pub(crate) token_budget: usize,
    /// Tokenization tasks per batch.
    pub(crate) tokenize_batch: usize,
    pub(crate) model: ModelId,
    pub(crate) setup: ModelSetup,
    /// Whether the CPU encodes; off when a GPU encodes alone.
    pub(crate) encode: bool,
    /// Indexes the CPU writes and scores.
    pub(crate) indexes: Vec<Arc<dyn Index>>,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) counters: Arc<DeviceCounters>,
}
