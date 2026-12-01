use crate::a::d_type::DType;
use crate::b::write_kernel_args::WriteKernelArgs;

impl WriteKernelArgs {
    /// Kernel encoding of `out_dtype`: 0 = F32, 1 = F16, 2 = BF16.
    pub(crate) fn out_dtype_code(&self) -> u32 {
        match self.out_dtype {
            DType::F16 => 1,
            DType::BF16 => 2,
            _ => 0,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_write_kernel_args_out_dtype_code.rs"]
mod tests;
