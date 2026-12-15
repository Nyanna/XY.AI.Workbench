use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use std::marker::Send;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::time::Duration;

pub(crate) fn finish<T: Send + 'static>(f: JobFuture<T>) -> T {
    match f.wait_timeout(Duration::from_secs(60)) {
        Ok(r) => r.expect("job panicked"),
        Err(_) => panic!("job timed out"),
    }
}
