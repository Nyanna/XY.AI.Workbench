use crate::d::background_pool::BackgroundPool;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::thread;
use std::thread::yield_now;

#[test]
fn try_get_yields_once() {
    let pool = BackgroundPool::new("g", 1).unwrap();
    let mut f = pool.submit(|| 7).unwrap();
    let r = loop {
        if let Some(r) = f.try_get() {
            break r;
        }
        yield_now();
    };
    assert_eq!(r, Ok(7));
    assert!(f.is_done());
    assert!(f.try_get().is_none());
}
