use crate::p::gpu_subengine::GpuSubengine;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::t::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::t::gpu_workspace::GpuWorkspace;
use crate::t::index_store::IndexStore;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::path::PathBuf;
use std::sync::Arc;

/// A GPU index write runner over an index store attached to GPU 0.
pub(crate) struct IndexRig {
    pub(crate) runner: GpuIndexWriteRunner,
    pub(crate) workspace: Arc<GpuWorkspace>,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) store: Arc<IndexStore>,
    pub(crate) sub: Arc<GpuSubengine>,
    pub(crate) _manager: GpuDeviceManager,
    pub(crate) dir: PathBuf,
}
