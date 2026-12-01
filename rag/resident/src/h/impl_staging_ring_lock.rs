use crate::f::inner_staging::InnerStaging;
use crate::g::staging_ring::StagingRing;
use std::sync::MutexGuard;

impl StagingRing {
    pub(crate) fn lock(&self) -> MutexGuard<'_, InnerStaging> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }
}
