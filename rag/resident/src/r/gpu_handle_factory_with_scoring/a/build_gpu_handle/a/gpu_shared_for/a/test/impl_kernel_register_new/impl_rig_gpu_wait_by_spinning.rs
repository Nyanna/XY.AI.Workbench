use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::h::gpu_kernels::GpuKernels;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::spin_limit::SPIN_LIMIT;
use std::cmp::PartialOrd;
use std::hint::spin_loop;
use std::option::Option::Some;
use std::time::Instant;

impl<const DIM: usize> RigGpu<DIM> {
    pub(crate) fn wait_by_spinning(&mut self) {
            let start = Instant::now();
            loop {
                if let Some(gap) = self.doorbell.poll().unwrap() {
                    assert_eq!(gap.last(), self.kernels.launched());
                    gap.close();
                    return;
                }
                assert!(start.elapsed() < SPIN_LIMIT, "doorbell did not advance");
                spin_loop();
            }
        }
}
