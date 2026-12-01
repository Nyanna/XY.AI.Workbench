use crate::i::manifest::Manifest;
use crate::a::manifest_generation::ManifestGeneration;
use crate::h::manifest_inner::ManifestInner;

impl Manifest {
    pub(crate) fn generation(&self) -> ManifestGeneration {
        self.inner.generation
    }
}
