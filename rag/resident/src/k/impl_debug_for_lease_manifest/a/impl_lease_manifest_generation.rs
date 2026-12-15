use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::a::manifest_generation::ManifestGeneration;

impl LeaseManifest {
    pub(crate) fn generation(&self) -> ManifestGeneration {
        self.manifest.generation()
    }
}
