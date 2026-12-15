use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use log::debug;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl<E> TaskContext<E> {
    pub(crate) fn fail(&self, error: E) -> bool {
        match self.first_error.set(error) {
            Ok(()) => {
                self.cancelled.store(true, SeqCst);
                warn!("task {} cancelled due to error", self.id);
                true
            }
            Err(_) => {
                debug!("task {}: additional error discarded", self.id);
                false
            }
        }
    }
}
