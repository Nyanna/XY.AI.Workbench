use crate::a::d_type::DType;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;
use crate::b::doorbell::Doorbell;
use crate::h::gpu_kernels::GpuKernels;
use crate::e::lane::Lane;
use cudarc::driver::CudaContext;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) struct RigGpu<const DIM: usize> {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) dtype: DType,
        pub(crate) kernels: GpuKernels<DIM>,
        pub(crate) lane: Lane,
        pub(crate) doorbell: Doorbell,
        pub(crate) completed_dev: u64,
        pub(crate) block_ctr: DevBuf,
        pub(crate) dir: PathBuf,
    }
