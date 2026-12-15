use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use std::cmp::PartialOrd;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Duration;
use crate::b::lifecycle_error::LifecycleError::InvalidConfig;

impl LifecycleConfig {
    pub(crate) fn new(
        ram_ttl: Duration,
        vram_ttl: Duration,
        backoff: Duration,
    ) -> Result<Self, LifecycleError> {
        if vram_ttl <= ram_ttl {
            return Err(InvalidConfig);
        }
        Ok(Self { ram_ttl, vram_ttl, backoff })
    }
}
