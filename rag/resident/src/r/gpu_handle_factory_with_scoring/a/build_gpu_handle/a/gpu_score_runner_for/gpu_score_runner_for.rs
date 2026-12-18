use crate::h::gpu_score_calibration::GpuScoreCalibration;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::g::index_store::IndexStore;
use crate::a::kernel_dense_dot::KERNEL_DENSE_DOT;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::b::norm_cache::NormCache;
use crate::e::pending_score::PendingScore;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::n::step_closer::StepCloser;
use crate::a::task_id::TaskId;
use crate::a::lock::lock;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_score_runner_for::a::register_gpu_kernels::register_gpu_kernels::register_gpu_kernels;
use std::clone::Clone;
use std::collections::HashMap;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;
use crate::d::index::Index;
/// Scorer runner of `store` on `sub`; the index must be attached to `sub`. Registers the scoring
/// kernels if needed.
pub(crate) fn gpu_score_runner_for(
    sub: &GpuSubengine,
    store: Arc<dyn Index>,
    workspace: Arc<GpuWorkspace>,
    closer: StepCloser,
    dimension: usize,
    profiles: Vec<PrecisionProfile>,
) -> Result<GpuScoreRunner, String> {
    let memory = lock(&sub.indexes)
        .get(&store.id())
        .cloned()
        .ok_or_else(|| format!("index {} is not attached to the GPU", store.id()))?;
    let kernels = Arc::clone(&sub.shared.kernels);
    if !lock(&kernels.sources).contains_key(KERNEL_DENSE_DOT) {
        register_gpu_kernels(&kernels).map_err(|e| format!("scoring kernels: {e:?}"))?;
    }
    Ok(GpuScoreRunner {
        store,
        require_complete: false,
        memory,
        kernels,
        workspace,
        closer,
        dimension,
        profiles,
        selector: ProfileSelector::default(),
        calibration: None,
        norms: NormCache::default(),
        pending: Mutex::new(HashMap::new()),
        in_flight: Mutex::new(0),
        watching: AtomicBool::new(false),
    })
}
