use crate::j::manifest_store::ManifestStore;
use crate::e::retired_manifest::RetiredManifest;
use crate::a::lock::lock;

impl ManifestStore {
    pub(crate) fn retired_count(&self) -> usize {
        lock(&self.retire).len()
    }
}
