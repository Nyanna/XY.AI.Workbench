use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use std::cmp::Ord;

impl Tracked {
    pub(crate) fn reprioritize(&mut self, floor: f64) {
        let size = self.spec.size.max(1) as f64;
        self.priority = floor + (self.hits as f64 * self.spec.reload_cost) / size;
    }
}
