use crate::a::kernel_dense_dot::KERNEL_DENSE_DOT;
use crate::a::lock::lock;
use crate::a::profile_selector::ProfileSelector;
use crate::c::precision_profile::PrecisionProfile;
use crate::i::register_gpu_kernels::register_gpu_kernels::register_gpu_kernels;
use crate::p::gpu_subengine::GpuSubengine;
use crate::t::gpu_score_runner::GpuScoreRunner;
use crate::t::gpu_workspace::GpuWorkspace;
use crate::t::index_store::IndexStore;
use crate::t::norm_cache::NormCache;
use crate::t::step_closer::StepCloser;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
/// Scorer runner of `store` on `sub`; the index must be attached to `sub`. Registers the scoring
/// kernels if needed.
pub(crate) fn gpu_score_runner_for(
    sub: &GpuSubengine,
    store: Arc<IndexStore>,
    workspace: Arc<GpuWorkspace>,
    closer: StepCloser,
    dimension: usize,
    profiles: Vec<PrecisionProfile>,
) -> Result<GpuScoreRunner, String> {
    let memory = lock(&sub.indexes)
        .get(&store.id)
        .cloned()
        .ok_or_else(|| format!("index {} is not attached to the GPU", store.id))?;
    let kernels = Arc::clone(&sub.shared.kernels);
    if !lock(&kernels.sources).contains_key(KERNEL_DENSE_DOT) {
        register_gpu_kernels(&kernels).map_err(|e| format!("scoring kernels: {e:?}"))?;
    }
    Ok(GpuScoreRunner {
        store,
        memory,
        kernels,
        workspace,
        closer,
        dimension,
        profiles,
        selector: ProfileSelector::default(),
        norms: NormCache::default(),
        pending: Mutex::new(HashMap::new()),
        in_flight: Mutex::new(0),
        watching: AtomicBool::new(false),
    })
}
