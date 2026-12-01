use crate::d::update_queue::UpdateQueue;
use std::default::Default;

impl UpdateQueue {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}
