use crate::a::lifecycle_config::LifecycleConfig;
use std::time::Duration;

impl LifecycleConfig {
    pub(crate) fn ram_ttl(&self) -> Duration {
        self.ram_ttl
    }
}
