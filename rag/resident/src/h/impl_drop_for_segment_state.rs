use crate::d::event::Event;
use crate::e::markers::Markers;
use crate::b::region_handle::RegionHandle;
use crate::e::retired_manifest::RetiredManifest;
use crate::g::segment_state::SegmentState;
use crate::a::lock::lock;
use std::ops::Drop;
use std::sync::PoisonError;
use std::mem::take;

impl Drop for SegmentState {
    fn drop(&mut self) {
        let markers = self.markers.get_mut().unwrap_or_else(PoisonError::into_inner);
        let markers = take(&mut markers.events);
        lock(&self.retire)
            .push(RetiredManifest {
                region: self.region,
                markers,
            });
    }
}
