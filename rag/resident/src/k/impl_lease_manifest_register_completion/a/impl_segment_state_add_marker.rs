use crate::d::event::Event;
use crate::a::min_marker_prune::MIN_MARKER_PRUNE;
use crate::e::markers::Markers;
use crate::g::segment_state::SegmentState;
use crate::f::is_done::is_done;
use crate::a::lock::lock;
use std::cmp::Ord;

impl SegmentState {
    pub(crate) fn add_marker(&self, marker: Event) {
        let mut m = lock(&self.markers);
        if m.events.len() >= m.prune_at {
            m.events.retain(|e| !is_done(e));
            m.prune_at = (m.events.len() * 2).max(MIN_MARKER_PRUNE);
        }
        m.events.push(marker);
    }
}
