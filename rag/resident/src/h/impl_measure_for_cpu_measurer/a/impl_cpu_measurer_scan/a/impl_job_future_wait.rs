use crate::c::future_shared::FutureShared;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::b::slot_background::SlotBackground;
use crate::a::lock::lock;
use std::marker::Send;
use std::ops::DerefMut;
use std::result::Result;

impl<T: Send + 'static> JobFuture<T> {
    pub(crate) fn wait(self) -> Result<T, JobError> {
        let mut slot = lock(&self.shared.slot);
        loop {
            match std::mem::replace(&mut *slot, SlotBackground::Taken) {
                SlotBackground::Ready(r) => return r,
                other => *slot = other,
            }
            slot = self.shared.cv.wait(slot).unwrap_or_else(|e| e.into_inner());
        }
    }
}

#[cfg(test)]
#[path = "test/impl_job_future_wait.rs"]
mod tests;
