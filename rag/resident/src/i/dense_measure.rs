use crate::h::gpu_workspace::GpuWorkspace;
use crate::a::kernel_params::KernelParams;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::rows_gpu::ROWSGpu;
use crate::b::region_handle::RegionHandle;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

pub(crate) struct DenseMeasure {
    pub(crate) lane: Mutex<Lane>,
    pub(crate) kernels: Arc<KernelRegister>,
    pub(crate) workspace: Arc<GpuWorkspace>,
    pub(crate) region: RegionHandle,
    pub(crate) params: KernelParams,
    pub(crate) expected: [f32; ROWSGpu],
    pub(crate) offsets: [usize; 2],
    pub(crate) dim: usize,
    pub(crate) in_flight: AtomicBool,
}
