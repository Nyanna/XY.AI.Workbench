use crate::a::lifecycle_config::LifecycleConfig;
use std::time::Duration;

impl LifecycleConfig {
    pub(crate) fn backoff(&self) -> Duration {
        self.backoff
    }
}
