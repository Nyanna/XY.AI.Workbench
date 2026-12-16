use crate::a::clock::Clock;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::step_clock_gpu::StepClockGpu;
use std::sync::atomic::Ordering;

impl Clock for StepClockGpu {
    fn now_ns(&self) -> u64 {
        self.now.fetch_add(self.step, Ordering::SeqCst)
    }
}
