use crate::a::task_id::TaskId;
use crate::a::profile_selector::ProfileSelector;
use crate::c::precision_profile::PrecisionProfile;
use crate::g::kernel_register::KernelRegister;
use crate::o::index_memory::IndexMemory;
use crate::t::gpu_workspace::GpuWorkspace;
use crate::t::index_store::IndexStore;
use crate::t::norm_cache::NormCache;
use crate::t::pending_score::PendingScore;
use crate::t::step_closer::StepCloser;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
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
    pub(crate) norms: NormCache,
    /// Launched scorings by task.
    pub(crate) pending: Mutex<HashMap<TaskId, PendingScore>>,
    /// Launches whose kernels have not completed. The mirror is only changed between launches.
    pub(crate) in_flight: Mutex<usize>,
    /// A reconciliation ran, so the index reports changes since.
    pub(crate) watching: AtomicBool,
}
