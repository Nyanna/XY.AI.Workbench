use crate::d::background_pool::BackgroundPool;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::panic::panic_any;

#[test]
fn panic_is_caught_and_worker_survives() {
    let pool = BackgroundPool::new("p", 1).unwrap();
    let a = pool.submit(|| -> i32 { panic!("boom") }).unwrap();
    let b = pool.submit(|| -> i32 { panic_any(5u8) }).unwrap();
    assert_eq!(a.wait(), Err(JobError::Panicked("boom".into())));
    assert_eq!(b.wait(), Err(JobError::Panicked("unknown panic".into())));
    assert_eq!(pool.submit(|| 1).unwrap().wait(), Ok(1));
}
