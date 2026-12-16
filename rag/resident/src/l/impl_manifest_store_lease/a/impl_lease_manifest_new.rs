use std::sync::atomic::Ordering::AcqRel;
use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;

impl LeaseManifest {
    pub(crate) fn new(manifest: Manifest) -> LeaseManifest {
        manifest.inner.leases.fetch_add(1, AcqRel);
        LeaseManifest { manifest }
    }
}
