use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;
use std::ops::Drop;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::AcqRel;

impl Drop for LeaseManifest {
    fn drop(&mut self) {
        self.manifest.inner.leases.fetch_sub(1, AcqRel);
    }
}
