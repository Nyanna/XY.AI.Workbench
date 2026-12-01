use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::a::lock::lock;

impl LoadedQueue {
    pub(crate) fn len(&self) -> usize {
        lock(&self.queue).len()
    }
}
