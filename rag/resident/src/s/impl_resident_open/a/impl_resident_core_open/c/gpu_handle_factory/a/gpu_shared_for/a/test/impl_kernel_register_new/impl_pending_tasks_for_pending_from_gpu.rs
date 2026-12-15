use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::pending_from_gpu::PendingFromGpu;
use crate::a::pending_tasks::PendingTasks;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl PendingTasks for PendingFromGpu {
    fn productive_waiting(&self) -> bool {
        self.calls.fetch_add(1, SeqCst) + 1 >= self.from
    }
}
