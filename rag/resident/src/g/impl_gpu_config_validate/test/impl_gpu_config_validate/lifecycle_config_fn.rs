use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use std::time::Duration;

pub(crate) fn lifecycleConfig(ram: u64, vram: u64) -> LifecycleConfig {
    LifecycleConfig::new(Duration::from_secs(ram), Duration::from_secs(vram), Duration::from_secs(5))
        .unwrap()
}
