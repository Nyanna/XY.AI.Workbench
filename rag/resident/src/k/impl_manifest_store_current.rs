use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;
use crate::j::manifest_store::ManifestStore;

impl ManifestStore {
    pub(crate) fn current(&self) -> Manifest {
        Manifest {
            inner: self.current.load_full(),
        }
    }
}
