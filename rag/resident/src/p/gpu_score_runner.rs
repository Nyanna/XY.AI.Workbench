use crate::h::gpu_workspace::GpuWorkspace;
use crate::o::index_memory::IndexMemory;
use crate::g::index_store::IndexStore;
use crate::g::kernel_register::KernelRegister;
use crate::b::norm_cache::NormCache;
use crate::e::pending_score::PendingScore;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::n::step_closer::StepCloser;
use crate::a::task_id::TaskId;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;
use crate::a::fingerprint::Fingerprint;
use crate::e::calibration_record::CalibrationRecord;
use crate::h::resource_calibration::ResourceCalibration;
/// Runner of a `scorer:<index>` resource of a GPU: Similarity scores a query against the VRAM
/// mirror of `store` on the lane, TopK trims the ranked hits.
pub(crate) struct GpuScoreRunner {
    pub(crate) store: Arc<IndexStore>,
    pub(crate) memory: Arc<IndexMemory>,
    pub(crate) kernels: Arc<KernelRegister>,
    pub(crate) workspace: Arc<GpuWorkspace>,
    pub(crate) closer: StepCloser,
    /// Row width of the stored vectors.
    pub(crate) dimension: usize,
    /// Calibrated profiles; the wish of a task selects among those fitting the index.
    pub(crate) profiles: Vec<PrecisionProfile>,
    pub(crate) selector: ProfileSelector,
    pub(crate) calibration: Option<Arc<GpuScoreCalibration>>,
    pub(crate) norms: NormCache,
    /// Launched scorings by task.
    pub(crate) pending: Mutex<HashMap<TaskId, PendingScore>>,
    /// Launches whose kernels have not completed. The mirror is only changed between launches.
    pub(crate) in_flight: Mutex<usize>,
    /// A reconciliation ran, so the index reports changes since.
    pub(crate) watching: AtomicBool,
}
pub(crate) struct GpuScoreCalibration {
    pub(crate) cache: ResourceCalibration,
    pub(crate) measure: Box<
        dyn Fn(&Fingerprint) -> Result<CalibrationRecord, String> + Send + Sync,
    >,
}
