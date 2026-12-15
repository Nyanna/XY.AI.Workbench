use crate::c::future_shared::FutureShared;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::b::slot_background::SlotBackground;
use crate::a::lock::lock;
use std::cmp::PartialOrd;
use std::marker::Send;
use std::ops::DerefMut;
use std::ops::Sub;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Duration;
use std::time::Instant;
use crate::b::slot_background::SlotBackground::Ready;
use crate::b::slot_background::SlotBackground::Taken;
use std::mem::replace;

impl<T: Send + 'static> JobFuture<T> {
    pub(crate) fn wait_timeout(self, timeout: Duration) -> Result<Result<T, JobError>, Self> {
        let deadline = Instant::now().checked_add(timeout);
        {
            let mut slot = lock(&self.shared.slot);
            loop {
                match replace(&mut *slot, Taken) {
                    Ready(r) => return Ok(r),
                    other => *slot = other,
                }
                let remaining = match deadline {
                    Some(d) => {
                        let now = Instant::now();
                        if now >= d {
                            break;
                        }
                        d - now
                    }
                    None => Duration::from_secs(3600),
                };
                slot = self
                    .shared
                    .cv
                    .wait_timeout(slot, remaining)
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
        }
        Err(self)
    }
}
