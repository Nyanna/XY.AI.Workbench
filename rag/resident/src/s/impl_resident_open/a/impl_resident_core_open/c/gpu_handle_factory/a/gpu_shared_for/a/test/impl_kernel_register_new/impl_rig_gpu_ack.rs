use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::h::gpu_kernels::GpuKernels;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;

impl<const DIM: usize> RigGpu<DIM> {
    pub(crate) fn ack(&mut self) {
            let n = self.kernels.launched();
            let gap = self.doorbell.poll().unwrap().expect("completed did not advance");
            assert_eq!(gap.last(), n);
            assert_eq!(gap.len(), 1);
            gap.close();
        }
}
