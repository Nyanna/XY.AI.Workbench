use crate::a::kernel_function::KernelFunction;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

/// Implemented by the GPU binding; enqueues the launch in the lane's stream order without
/// waiting for completion. `Err` carries the driver's cause text.
pub(crate) trait GpuLauncher: Send + Sync {
    fn launch(
        &self,
        function: &Arc<dyn KernelFunction>,
        lane: &Lane,
        cfg: &LaunchConfig,
        params: &[u8],
    ) -> Result<(), String>;
}
