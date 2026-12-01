#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use std::time::Instant;

impl FxEviction {
    pub(crate) fn new() -> FxEviction {
        FxEviction::with_origin(Instant::now())
    }
}
