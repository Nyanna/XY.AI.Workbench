#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::call_embedding::CallEmbedding;
use crate::a::d_type::DType;
use crate::c::gpu_kernel::GpuKernel;
use crate::a::kernel_function::KernelFunction;
use crate::b::kernel_key::KernelKey;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::variant::Variant;
use crate::b::write_kernel_args::WriteKernelArgs;
use crate::f::write_kernel_launcher::WriteKernelLauncher;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl WriteKernelLauncher for MockLauncherEmbedding {
    fn launch(
        &self,
        _lane: &Lane,
        kernel: &GpuKernel,
        args: &WriteKernelArgs,
        result: &LibTensor,
    ) -> Result<(), String> {
        self.log.lock().unwrap().push("launch");
        self.calls
            .lock()
            .unwrap()
            .push(CallEmbedding {
                symbol: kernel.function.symbol().to_string(),
                key_dtype: kernel.key.dtype,
                key_variant: kernel.key.variant,
                args: *args,
                dims: result.dims().to_vec(),
            });
        match &self.fail {
            Some(t) => Err(t.clone()),
            None => Ok(()),
        }
    }
}
