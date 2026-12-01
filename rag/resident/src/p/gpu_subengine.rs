use crate::d::detected_capabilities::DetectedCapabilities;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use crate::i::gpu_shared::GpuShared;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::h::index_shared::IndexShared;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::resource_key_type::ResourceKey;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::i::subengine_core::SubengineCore;
use crate::j::vram_manager::VramManager;
use std::collections::HashMap;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

/// The sub-engine of one GPU.
pub(crate) struct GpuSubengine {
    pub(crate) info: GpuDeviceInfo,
    pub(crate) backend: Arc<dyn GpuBackendBackend>,
    pub(crate) cfg: GpuConfig,
    pub(crate) detected: DetectedCapabilities,
    pub(crate) shared: GpuShared,
    pub(crate) core: Arc<SubengineCore>,
    pub(crate) vram: Arc<VramManager>,
    pub(crate) lanes: GpuLaneFactory,
    pub(crate) offers: Vec<ResourceKind>,
    pub(crate) encoders: ResourceRegistry<LoadedEncoder>,
    pub(crate) models: Mutex<HashMap<ModelId, ResourceKey>>,
    pub(crate) segments: Mutex<Option<Arc<IndexShared>>>,
    pub(crate) indexes: Mutex<HashMap<IndexId, Arc<IndexMemory>>>,
}

#[cfg(test)]
#[path = "test/gpu_subengine.rs"]
mod tests;
