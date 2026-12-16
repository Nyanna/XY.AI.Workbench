#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use std::ops::Add;
use std::time::Duration;
use std::time::Instant;

impl FxEviction {
    pub(crate) fn at(&self, secs: u64) -> Instant {
        self.t0 + Duration::from_secs(secs)
    }
}
