use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;

impl ManifestStore {
    pub(crate) fn lease(&self) -> LeaseManifest {
        LeaseManifest::new(self.current())
    }
}
