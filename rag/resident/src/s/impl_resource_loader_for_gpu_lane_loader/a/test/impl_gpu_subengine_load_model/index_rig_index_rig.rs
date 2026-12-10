use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::g::index_store::IndexStore;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::path::PathBuf;
use std::sync::Arc;

/// A GPU index write runner over an index store attached to GPU 0.
pub(crate) struct IndexRigIndexRig {
    pub(crate) runner: GpuIndexWriteRunner,
    pub(crate) workspace: Arc<GpuWorkspace>,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) store: Arc<IndexStore>,
    pub(crate) sub: Arc<GpuSubengine>,
    pub(crate) _manager: GpuDeviceManager,
    pub(crate) dir: PathBuf,
}
