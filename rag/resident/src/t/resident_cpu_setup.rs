use crate::a::model_id::ModelId;
use crate::b::normalization_params::NormalizationParams;
use crate::c::model_descriptor::ModelDescriptor;
use crate::k::impl_cpu_subengine_register_model::a::model_setup::ModelSetup;
use crate::t::cpu_setup::CpuSetup;
use crate::t::device_counters::DeviceCounters;
use crate::t::index_store::IndexStore;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;
use std::vec::Vec;

/// CPU sub-engine setup of the resident engine; without `encode` the CPU only tokenizes, and
/// `indexes` are the indexes it writes and scores.
pub(crate) fn resident_cpu_setup(
    descriptor: &ModelDescriptor,
    encode: bool,
    indexes: Vec<Arc<IndexStore>>,
    plans: WritePlanRegistry,
    counters: Arc<DeviceCounters>,
) -> CpuSetup {
    CpuSetup {
        cores: if encode { 2 } else { 1 },
        lanes_per_core: 1,
        token_budget: 4096,
        tokenize_batch: 8,
        model: ModelId(descriptor.model_id.clone()),
        setup: ModelSetup {
            descriptor: Arc::new(descriptor.clone()),
            normalization: NormalizationParams::default(),
            external_normalizer: None,
        },
        encode,
        indexes,
        plans,
        counters,
    }
}
