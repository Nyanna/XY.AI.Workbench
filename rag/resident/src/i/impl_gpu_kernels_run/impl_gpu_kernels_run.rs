use crate::d::gpu_kernel_error::GpuKernelError::AckBehind;
use crate::d::gpu_kernel_error::GpuKernelError::Lane as GpuKernelErrorLane;
use crate::d::gpu_kernel_error::GpuKernelError::Launch;
use crate::d::gpu_kernel_error::GpuKernelError::UnsupportedDType;
use crate::i::impl_gpu_kernels_run::a::block_threads::BLOCK_THREADS;
use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::b::gpu_dtypes::GPU_DTYPES;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::f::gpu_launcher::GpuLauncher;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::launch_config::LaunchConfig;
use crate::i::impl_gpu_kernels_run::a::params_size::PARAMS_SIZE;
use crate::a::lock::lock;
use std::cmp::Ord;
use std::ops::Deref;
use std::ops::DerefMut;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result;

impl<const DIM: usize> GpuKernels<DIM> {
    pub(crate) fn run(
        &self,
        kernel: &'static str,
        lane: &mut Lane,
        doc_dtype: DTypeD,
        p: &KernelParams,
        acked: u64,
    ) -> Result<Event, GpuKernelError> {
        if !GPU_DTYPES.contains(&doc_dtype) {
            return Err(UnsupportedDType(doc_dtype));
        }
        Self::validate(p, lane.params().len())?;
        let mut launched = lock(&self.launched);
        let n = *launched;
        if n >= 1 && acked < n {
            return Err(AckBehind {
                required: n,
                acked,
            });
        }
        let function = self.function(kernel, doc_dtype)?;
        lane.params_mut()[..PARAMS_SIZE].copy_from_slice(&p.to_bytes());
        let cfg = LaunchConfig {
            grid: p.slot_total().max(1),
            block: BLOCK_THREADS,
            dynamic_shared: 0,
        };
        self.launcher
            .launch(&function, lane, &cfg, &lane.params()[..PARAMS_SIZE])
            .map_err(|cause| Launch {
                kernel,
                grid: cfg.grid,
                block: cfg.block,
                cause,
            })?;
        *launched = n + 1;
        lane.record_event().map_err(GpuKernelErrorLane)
    }
}
