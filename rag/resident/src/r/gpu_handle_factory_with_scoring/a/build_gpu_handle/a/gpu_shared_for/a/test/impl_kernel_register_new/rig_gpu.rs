use crate::a::d_type_d::DTypeD;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use crate::b::doorbell::Doorbell;
use crate::h::gpu_kernels::GpuKernels;
use crate::e::lane::Lane;
use cudarc::driver::CudaContext;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) struct RigGpu<const DIM: usize> {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) dtype: DTypeD,
        pub(crate) kernels: GpuKernels<DIM>,
        pub(crate) lane: Lane,
        pub(crate) doorbell: Doorbell,
        pub(crate) completed_dev: u64,
        pub(crate) block_ctr: DevBuf,
        pub(crate) dir: PathBuf,
    }
