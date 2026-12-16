use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait;
use crate::d::gpu_kernel_error::GpuKernelError::AckBehind;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait::Event as WaitEvent;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait::EventAfterAckProbe;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::wait::Wait::Spin;
use std::cmp::PartialEq;
use std::ops::Index;

pub(crate) fn settleGpu<const DIM: usize>(
        rig: &mut RigGpu<DIM>,
        p: &KernelParams,
        ev: Event,
        wait: Wait,
    ) {
        match wait {
            Spin => rig.wait_by_spinning(),
            WaitEvent | EventAfterAckProbe => {
                ev.wait().unwrap();
                if wait == EventAfterAckProbe {
                    let n = rig.kernels.launched();
                    let behind = AckBehind {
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
