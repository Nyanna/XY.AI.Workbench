use crate::a::d_type_d::DTypeD;
use crate::b::device_counters::DeviceCounters;
use crate::e::gpu_config::GpuConfig;
use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::c::precision_profile::PrecisionProfile;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::path::PathBuf;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::index_id::IndexId;
use crate::d::index::Index;
/// Configuration of the resident GPU sub-engine handle of one device.
pub(crate) struct GpuSetup {
    pub(crate) ordinal: u32,
    /// Arena capacities, headroom and lanes of the device; see `resident_gpu_config`.
    pub(crate) gpu: GpuConfig,
    /// Receives the intermediate files of the kernel compiler.
    pub(crate) work_dir: PathBuf,
    /// Upper bound of rows × padded sequence length of one encoder batch.
    pub(crate) token_budget: usize,
    pub(crate) model: ModelId,
    pub(crate) encode: bool,
    pub(crate) descriptor: Arc<ModelDescriptor>,
    /// Compute dtypes with an encoder of their own; the first one serves steps without a dtype.
    /// Empty: the compute dtype of the device.
    pub(crate) encoder_dtypes: Vec<DTypeD>,
    /// Rows per VRAM segment of an index.
    pub(crate) segment_rows: u64,
    /// Indexes the GPU writes and scores.
    pub(crate) indexes: Vec<Arc<dyn Index>>,
    pub(crate) require_complete: bool,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) counters: Arc<DeviceCounters>,
    /// Calibrated scoring profiles of the device; without one, scoring uses the storage dtype.
    pub(crate) profiles: Vec<PrecisionProfile>,
}
