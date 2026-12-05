use crate::d::background_pool::BackgroundPool;
use crate::c::capability_set::CapabilitySet;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::i::cpu_manager::CpuManager;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::e::model_entry::ModelEntry;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::i::subengine_core::SubengineCore;
use std::collections::HashMap;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use std::vec::Vec;
pub(crate) struct CpuSubengine {
    pub(crate) name: String,
    /// Workers currently executing a batch on one of the CPU lane resources.
    pub(crate) active_workers: Arc<AtomicUsize>,
    /// Logical cores of the machine.
    pub(crate) cores: usize,
    pub(crate) core: Arc<SubengineCore>,
    pub(crate) models: Arc<ModelRegistry>,
    pub(crate) own_capabilities: CapabilitySet,
    pub(crate) offers: Vec<ResourceKind>,
    pub(crate) ram_ttl: Duration,
    pub(crate) kernels: Arc<CpuKernelRegister>,
    pub(crate) manager: CpuManager,
    pub(crate) encoders: ResourceRegistry<LoadedEncoder>,
    pub(crate) tokenizers: ResourceRegistry<LoadedTokenizer>,
    pub(crate) entries: Mutex<HashMap<ModelId, ModelEntry>>,
    pub(crate) calibration: BackgroundPool,
}
#[cfg(test)]
#[path = "test/cpu_subengine.rs"]
mod tests;
use std::sync::atomic::AtomicUsize;
