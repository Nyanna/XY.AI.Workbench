use crate::c::gpu_kernel::GpuKernel;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::b::write_kernel_args::WriteKernelArgs;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

/// Implemented by the GPU binding.
pub(crate) trait WriteKernelLauncher: Send + Sync {
    /// Reads the device pointer of `result` and enqueues `kernel` on the stream of `lane` with
    /// `num_vectors` blocks of 32 threads. Does not wait for completion.
    fn launch(
        &self,
        lane: &Lane,
        kernel: &GpuKernel,
        args: &WriteKernelArgs,
        result: &LibTensor,
    ) -> Result<(), String>;
}
