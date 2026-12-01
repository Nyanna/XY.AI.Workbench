use crate::a::job_error::JobError;
use std::result::Result;

pub(crate) enum SlotBackground<T> {
    Pending,
    Ready(Result<T, JobError>),
    Taken,
}
