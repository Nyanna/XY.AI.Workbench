use crate::d::event::Event;
use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;
use crate::g::segment_state::SegmentState;
use crate::f::is_done::is_done;
use std::clone::Clone;

impl LeaseManifest {
    pub(crate) fn register_completion(&self, marker: &Event) {
        if is_done(marker) {
            return;
        }
        for state in &self.manifest.inner.states {
            state.add_marker(marker.clone());
        }
    }
}
