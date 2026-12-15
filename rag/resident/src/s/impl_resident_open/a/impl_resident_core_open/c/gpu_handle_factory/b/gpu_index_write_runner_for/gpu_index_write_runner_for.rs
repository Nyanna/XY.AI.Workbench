use crate::c::access_region::AccessRegion;
use crate::a::addr::Addr;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_readback::ArenaReadback;
use crate::a::generation::Generation;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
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
use crate::b::region_handle::RegionHandle;
use crate::n::step_closer::StepCloser;
use crate::a::task_id::TaskId;
use crate::j::vram_manager::VramManager;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::a::lock::lock;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::register_write_kernel;
use std::clone::Clone;
use std::collections::HashMap;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use crate::a::arena_kind::ArenaKind::IndexSegments;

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

/// Announced kernel writes one synchronization pass handles at most.
pub(crate) const SYNC_QUEUE: usize = 4096;

/// Readback over the reserved IndexSegments arena of `sub`.
pub(crate) fn arena_readback_for(sub: &GpuSubengine) -> Result<ArenaReadback, String> {
    let region = sub
        .vram()
        .arena_region(IndexSegments)
        .ok_or_else(|| "the IndexSegments arena is not reserved".to_string())?;
    let origin = RegionHandle {
        arena: IndexSegments,
        offset: 0,
        len: 0,
        generation: Generation(0),
    };
    let base = sub
        .backend
        .device_base(sub.info.ordinal, &origin)
        .ok_or_else(|| "the IndexSegments arena has no device address".to_string())?;
    Ok(ArenaReadback {
        region,
        base: base.0,
    })
}
