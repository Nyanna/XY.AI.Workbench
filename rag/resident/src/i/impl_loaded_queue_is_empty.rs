use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::a::lock::lock;

impl LoadedQueue {
    pub(crate) fn is_empty(&self) -> bool {
        lock(&self.queue).is_empty()
    }
}
