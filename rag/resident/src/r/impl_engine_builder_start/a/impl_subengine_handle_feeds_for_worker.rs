use crate::h::feed_step::FeedStep;
use crate::j::subengine_handle::SubengineHandle;
use std::boxed::Box;
use std::ops::Fn;
use std::vec::Vec;

impl SubengineHandle {
    /// Called once per worker; the returned steps share the sub-engine's loops.
    pub(crate) fn feeds_for_worker(&self) -> Vec<Box<dyn FeedStep>> {
        (self.feeds)()
    }
}
