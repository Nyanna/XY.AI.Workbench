use std::sync::atomic::Ordering::Acquire;
use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;

impl Manifest {
    pub(crate) fn lease_count(&self) -> usize {
        self.inner.leases.load(Acquire)
    }
}
