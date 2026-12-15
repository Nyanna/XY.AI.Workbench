use crate::c::future_shared::FutureShared;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::b::slot_background::SlotBackground;
use crate::a::lock::lock;
use std::marker::Send;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result;
use crate::b::slot_background::SlotBackground::Ready;
use crate::b::slot_background::SlotBackground::Taken;
use std::mem::replace;

impl<T: Send + 'static> JobFuture<T> {
    pub(crate) fn try_get(&mut self) -> Option<Result<T, JobError>> {
        let mut slot = lock(&self.shared.slot);
        match replace(&mut *slot, Taken) {
            Ready(r) => Some(r),
            other => {
                *slot = other;
                None
            }
        }
    }
}
