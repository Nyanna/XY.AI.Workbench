use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::a::lock::lock;

impl LoadedQueue {
    pub(crate) fn report(&self, seg: LoadedSegmentTypes) {
        lock(&self.queue).push_back(seg);
    }
}
