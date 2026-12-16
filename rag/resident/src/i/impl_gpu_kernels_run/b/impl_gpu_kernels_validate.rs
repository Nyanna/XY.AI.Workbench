use crate::d::gpu_kernel_error::GpuKernelError::InvalidParams;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::i::impl_gpu_kernels_run::a::params_size::PARAMS_SIZE;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl<const DIM: usize> GpuKernels<DIM> {
    pub(crate) fn validate(p: &KernelParams, param_block_len: usize) -> Result<(), GpuKernelError> {
        let invalid = |m: &str| Err(InvalidParams(m.to_string()));
        let total = p.slot_total();
        if p.query_len == 0 {
            return invalid("query_len must be at least 1");
        }
        if p.ring_cap == 0 {
            return invalid("ring_cap must be greater than 0");
        }
        if total > p.ring_cap {
            return invalid("slot count exceeds ring_cap");
        }
        if total > i32::MAX as u32 {
            return invalid("slot count exceeds i32::MAX");
        }
        if total > 0 && p.segment_count == 0 {
            return invalid("segment_count must be at least 1 when slots are scored");
        }
        if PARAMS_SIZE > param_block_len {
            return invalid("lane parameter block is smaller than the kernel parameters");
        }
        Ok(())
    }
}
