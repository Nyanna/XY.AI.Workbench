use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;

impl LeaseManifest {
    pub(crate) fn manifest(&self) -> &Manifest {
        &self.manifest
    }
}
