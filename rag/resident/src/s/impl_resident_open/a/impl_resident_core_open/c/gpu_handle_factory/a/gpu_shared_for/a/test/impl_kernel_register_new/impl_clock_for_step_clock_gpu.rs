use crate::a::clock::Clock;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::step_clock_gpu::StepClockGpu;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl Clock for StepClockGpu {
    fn now_ns(&self) -> u64 {
        self.now.fetch_add(self.step, SeqCst)
    }
}
