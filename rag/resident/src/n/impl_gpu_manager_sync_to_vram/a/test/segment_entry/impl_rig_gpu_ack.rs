use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::h::gpu_kernels::GpuKernels;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::rig_gpu::RigGpu;

impl<const DIM: usize> RigGpu<DIM> {
    pub(crate) fn ack(&mut self) {
            let n = self.kernels.launched();
            let gap = self.doorbell.poll().unwrap().expect("completed did not advance");
            assert_eq!(gap.last(), n);
            assert_eq!(gap.len(), 1);
            gap.close();
        }
}
