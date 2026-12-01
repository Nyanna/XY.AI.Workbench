use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::a::lock::lock;
use std::iter::Iterator;
use std::vec::Vec;

impl LoadedQueue {
    pub(crate) fn drain(&self) -> Vec<LoadedSegmentTypes> {
        lock(&self.queue).drain(..).collect()
    }
}
