use crate::d::arena_readback::ArenaReadback;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::m::gpu_manager::GpuManager;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::g::index_store::IndexStore;
use crate::n::index_sync::IndexSync;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::i::pending_index_write::PendingIndexWrite;
use crate::n::step_closer::StepCloser;
use crate::a::task_id::TaskId;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::b::gpu_index_write_runner_for::a::arena_readback_for::arena_readback_for::arena_readback_for;
use crate::a::lock::lock;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::register_write_kernel;
use std::clone::Clone;
use std::collections::HashMap;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use crate::d::index::Index;
/// IndexWrite runner of `store` on `sub`; the index must be attached to `sub`. Registers the
/// write kernel if needed.
pub(crate) fn gpu_index_write_runner_for(
    sub: &GpuSubengine,
    store: Arc<dyn Index>,
    workspace: Arc<GpuWorkspace>,
    plans: WritePlanRegistry,
    closer: StepCloser,
    dimension: usize,
) -> Result<GpuIndexWriteRunner, String> {
    let memory = lock(&sub.indexes)
        .get(&store.id())
        .cloned()
        .ok_or_else(|| format!("index {} is not attached to the GPU", store.id()))?;
    let kernels = Arc::clone(&sub.shared.kernels);
    if !lock(&kernels.sources).contains_key(WRITE_KERNEL_NAME) {
        register_write_kernel(&kernels).map_err(|e| format!("write kernel: {e:?}"))?;
    }
    let readback = Arc::new(arena_readback_for(sub)?);
    let sync = IndexSync::new(
        Arc::clone(&memory.gpu),
        Arc::clone(&store),
        readback,
        SYNC_QUEUE,
    );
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
/// Announced kernel writes one synchronization pass handles at most.
pub(crate) const SYNC_QUEUE: usize = 4096;
