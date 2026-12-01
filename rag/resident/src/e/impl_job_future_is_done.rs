use crate::c::future_shared::FutureShared;
use crate::d::job_future::JobFuture;
use crate::b::slot_background::SlotBackground;
use crate::a::lock::lock;
use std::marker::Send;
use std::ops::Deref;

impl<T: Send + 'static> JobFuture<T> {
    pub(crate) fn is_done(&self) -> bool {
        !matches!(* lock(& self.shared.slot), SlotBackground::Pending)
    }
}
