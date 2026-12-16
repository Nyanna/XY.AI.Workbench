use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::pending_from_gpu::PendingFromGpu;
use crate::a::pending_tasks::PendingTasks;
use std::sync::atomic::Ordering;

impl PendingTasks for PendingFromGpu {
    fn productive_waiting(&self) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst) + 1 >= self.from
    }
}
