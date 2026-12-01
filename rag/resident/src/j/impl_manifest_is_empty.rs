use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;
use crate::c::segment_spec::SegmentSpec;

impl Manifest {
    pub(crate) fn is_empty(&self) -> bool {
        self.inner.specs.is_empty()
    }
}
