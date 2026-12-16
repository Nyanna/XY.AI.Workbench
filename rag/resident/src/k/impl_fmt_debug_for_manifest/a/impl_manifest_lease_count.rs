use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;
use std::sync::atomic::Ordering;

impl Manifest {
    pub(crate) fn lease_count(&self) -> usize {
        self.inner.leases.load(Ordering::Acquire)
    }
}
