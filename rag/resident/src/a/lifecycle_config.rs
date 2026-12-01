use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LifecycleConfig {
    pub(crate) ram_ttl: Duration,
    pub(crate) vram_ttl: Duration,
    pub(crate) backoff: Duration,
}
