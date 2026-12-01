use crate::c::future_shared::FutureShared;
use std::sync::Arc;

/// Result container of one job.
pub(crate) struct JobFuture<T> {
    pub(crate) shared: Arc<FutureShared<T>>,
}

#[cfg(test)]
#[path = "test/job_future.rs"]
mod tests;
