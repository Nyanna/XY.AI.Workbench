use crate::a::task_id::TaskId;
use crate::g::kernel_register::KernelRegister;
use crate::o::index_memory::IndexMemory;
use crate::t::gpu_workspace::GpuWorkspace;
use crate::t::index_store::IndexStore;
use crate::t::index_sync::IndexSync;
use crate::t::pending_index_write::PendingIndexWrite;
use crate::t::step_closer::StepCloser;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

/// Runner of an `index:<index>` resource of a GPU. Rows that are still on the device are written
/// by the write kernel into the VRAM index and synchronized into `store` by `sync`; rows in host
/// memory go into `store` directly and reach VRAM through the mirror.
pub(crate) struct GpuIndexWriteRunner {
    pub(crate) store: Arc<IndexStore>,
    pub(crate) memory: Arc<IndexMemory>,
    pub(crate) sync: IndexSync,
    pub(crate) kernels: Arc<KernelRegister>,
    pub(crate) workspace: Arc<GpuWorkspace>,
    pub(crate) plans: WritePlanRegistry,
    pub(crate) closer: StepCloser,
    /// Row width of the stored vectors.
    pub(crate) dimension: usize,
    /// Launched writes by task.
    pub(crate) pending: Mutex<HashMap<TaskId, PendingIndexWrite>>,
}
