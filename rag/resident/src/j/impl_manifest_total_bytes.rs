use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;

impl Manifest {
    pub(crate) fn total_bytes(&self) -> u64 {
        self.inner.total_bytes
    }
}
