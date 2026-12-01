use crate::d::event::Event;
use crate::a::min_marker_prune::MIN_MARKER_PRUNE;
use crate::e::markers::Markers;
use crate::b::region_handle::RegionHandle;
use crate::f::retire_queue::RetireQueue;
use crate::e::retired_manifest::RetiredManifest;
use crate::g::segment_state::SegmentState;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl SegmentState {
    pub(crate) fn new(region: RegionHandle, retire: Arc<RetireQueue>) -> SegmentState {
        SegmentState {
            region,
            markers: Mutex::new(Markers {
                events: Vec::new(),
                prune_at: MIN_MARKER_PRUNE,
            }),
            retire,
        }
    }
}
