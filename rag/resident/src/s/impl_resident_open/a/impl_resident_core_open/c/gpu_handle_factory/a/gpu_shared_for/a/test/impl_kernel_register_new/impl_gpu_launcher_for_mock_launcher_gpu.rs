#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use crate::f::gpu_launcher::GpuLauncher;
use crate::a::kernel_function::KernelFunction;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl GpuLauncher for MockLauncherGpu {
    fn launch(
        &self,
        function: &Arc<dyn KernelFunction>,
        _lane: &Lane,
        cfg: &LaunchConfig,
        params: &[u8],
    ) -> Result<(), String> {
        if let Some(cause) = self.fail.lock().unwrap().clone() {
            return Err(cause);
        }
        self.calls
            .lock()
            .unwrap()
            .push(CallGpu {
                symbol: function.symbol().to_string(),
                cfg: cfg.clone(),
                paramsGpu: params.to_vec(),
            });
        Ok(())
    }
}
