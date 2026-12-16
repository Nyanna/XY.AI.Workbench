use crate::e::gpu_config::GpuConfig;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::config_fixture::configFixture;
use std::time::Duration;

pub(crate) fn model_cfg() -> GpuConfig {
    let mut cfg = configFixture();
    cfg.lifecycle = LifecycleConfig::new(
            Duration::from_secs(60),
            Duration::from_secs(120),
            Duration::from_secs(5),
        )
        .unwrap();
    cfg
}
