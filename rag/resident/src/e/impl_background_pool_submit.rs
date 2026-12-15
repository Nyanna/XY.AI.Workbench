use crate::d::background_pool::BackgroundPool;
use crate::c::future_shared::FutureShared;
use crate::a::job_background::JobBackground;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use crate::c::pool_shared::PoolShared;
use crate::b::queue_state::QueueState;
use crate::b::slot_background::SlotBackground;
use crate::a::lock::lock;
use crate::a::panic_payload_text::panic_payload_text;
use std::boxed::Box;
use std::clone::Clone;
use std::marker::Send;
use std::ops::DerefMut;
use std::ops::FnOnce;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use crate::a::job_error::JobError::Panicked;
use crate::a::pool_error::PoolError::ShutDown;
use crate::b::slot_background::SlotBackground::Pending;
use crate::b::slot_background::SlotBackground::Ready;

impl BackgroundPool {
    pub(crate) fn submit<T, F>(&self, job: F) -> Result<JobFuture<T>, PoolError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let fshared = Arc::new(FutureShared {
            slot: Mutex::new(Pending),
            cv: Condvar::new(),
        });
        let producer = Arc::clone(&fshared);
        let boxed: JobBackground = Box::new(move || {
            let result = catch_unwind(AssertUnwindSafe(job))
                .map_err(|p| Panicked(
                    panic_payload_text(&*p).unwrap_or("unknown panic").to_string(),
                ));
            *lock(&producer.slot) = Ready(result);
            producer.cv.notify_all();
        });
        {
            let mut st = lock(&self.shared.state);
            if st.closed {
                return Err(ShutDown);
            }
            st.jobs.push_back(boxed);
        }
        self.shared.cv.notify_one();
        Ok(JobFuture { shared: fshared })
    }
}
