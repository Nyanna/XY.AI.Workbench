use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl FxGpu {
    pub(crate) fn flushes(&self) -> usize {
        self.rigGpu.flushes.load(SeqCst)
    }
}
