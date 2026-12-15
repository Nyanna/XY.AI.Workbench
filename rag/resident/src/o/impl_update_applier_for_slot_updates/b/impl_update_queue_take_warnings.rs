use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
use std::ops::DerefMut;
use std::vec::Vec;
use std::mem::take;

impl UpdateQueue {
    /// Returns the warnings collected since the last call and clears them.
    pub(crate) fn take_warnings(&self) -> Vec<Warning> {
        take(&mut *self.lock_warnings())
    }
}
