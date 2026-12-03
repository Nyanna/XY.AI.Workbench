use crate::a::lock::lock;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
use crate::i::register_write_kernel::register_write_kernel::register_write_kernel;
use crate::p::gpu_subengine::GpuSubengine;
use crate::t::arena_readback_for::arena_readback_for;
use crate::t::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::t::gpu_workspace::GpuWorkspace;
use crate::t::index_store::IndexStore;
use crate::t::index_sync::IndexSync;
use crate::t::step_closer::StepCloser;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::clone::Clone;
use std::collections::HashMap;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;

/// Announced kernel writes one synchronization pass handles at most.
const SYNC_QUEUE: usize = 4096;

/// IndexWrite runner of `store` on `sub`; the index must be attached to `sub`. Registers the
/// write kernel if needed.
pub(crate) fn gpu_index_write_runner_for(
    sub: &GpuSubengine,
    store: Arc<IndexStore>,
    workspace: Arc<GpuWorkspace>,
    plans: WritePlanRegistry,
    closer: StepCloser,
    dimension: usize,
) -> Result<GpuIndexWriteRunner, String> {
    let memory = lock(&sub.indexes)
        .get(&store.id)
        .cloned()
        .ok_or_else(|| format!("index {} is not attached to the GPU", store.id))?;
    let kernels = Arc::clone(&sub.shared.kernels);
    if !lock(&kernels.sources).contains_key(WRITE_KERNEL_NAME) {
        register_write_kernel(&kernels).map_err(|e| format!("write kernel: {e:?}"))?;
    }
    let readback = Arc::new(arena_readback_for(sub)?);
    let sync = IndexSync::new(Arc::clone(&memory.gpu), Arc::clone(&store), readback, SYNC_QUEUE);
    Ok(GpuIndexWriteRunner {
        store,
        memory,
        sync,
        kernels,
        workspace,
        plans,
        closer,
        dimension,
        pending: Mutex::new(HashMap::new()),
    })
}
