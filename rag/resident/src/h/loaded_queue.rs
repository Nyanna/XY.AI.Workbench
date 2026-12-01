use crate::g::loaded_segment_types::LoadedSegmentTypes;
use std::clone::Clone;
use std::collections::VecDeque;
use std::default::Default;
use std::sync::Arc;
use std::sync::Mutex;

/// FIFO queue of reported segments. Clones share the queue.
#[derive(Clone, Default)]
pub(crate) struct LoadedQueue {
    pub(crate) queue: Arc<Mutex<VecDeque<LoadedSegmentTypes>>>,
}

#[cfg(test)]
#[path = "test/loaded_queue.rs"]
mod tests;
