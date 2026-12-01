use crate::a::lifecycle_config::LifecycleConfig;
use std::time::Duration;

impl LifecycleConfig {
    pub(crate) fn vram_ttl(&self) -> Duration {
        self.vram_ttl
    }
}
