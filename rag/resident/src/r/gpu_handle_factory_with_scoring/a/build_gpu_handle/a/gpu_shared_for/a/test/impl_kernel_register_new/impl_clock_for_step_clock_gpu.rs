use crate::a::clock::Clock;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::step_clock_gpu::StepClockGpu;
use std::sync::atomic::Ordering::SeqCst;

impl Clock for StepClockGpu {
    fn now_ns(&self) -> u64 {
        self.now.fetch_add(self.step, SeqCst)
    }
}
