use crate::d::background_pool::BackgroundPool;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use std::result::Result::Ok;

#[test]
fn runs_job_and_returns_result() {
    let pool = BackgroundPool::new("t", 2).unwrap();
    assert_eq!(pool.name(), "t");
    assert_eq!(pool.thread_count(), 2);
    assert_eq!(pool.submit(|| 21 * 2).unwrap().wait(), Ok(42));
}
