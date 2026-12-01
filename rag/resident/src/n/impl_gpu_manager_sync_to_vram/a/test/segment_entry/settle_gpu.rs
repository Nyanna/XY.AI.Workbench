#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::rig_gpu::RigGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::wait::Wait;
use std::cmp::PartialEq;
use std::ops::Index;

pub(crate) fn settleGpu<const DIM: usize>(
        rig: &mut RigGpu<DIM>,
        p: &KernelParams,
        ev: Event,
        wait: Wait,
    ) {
        match wait {
            Wait::Spin => rig.wait_by_spinning(),
            Wait::Event | Wait::EventAfterAckProbe => {
                ev.wait().unwrap();
                if wait == Wait::EventAfterAckProbe {
                    let n = rig.kernels.launched();
                    let behind = GpuKernelError::AckBehind {
                        required: n,
                        acked: n - 1,
                    };
                    assert_eq!(rig.launch(false, p).unwrap_err(), behind);
                    assert_eq!(rig.launch(true, p).unwrap_err(), behind);
                    assert_eq!(rig.kernels.launched(), n);
                }
                rig.ack();
            }
        }
        assert_eq!(rig.block_ctr.read::< u32 > (1) [0], 0);
    }
