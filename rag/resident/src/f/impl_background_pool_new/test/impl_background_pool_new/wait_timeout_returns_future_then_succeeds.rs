use crate::d::background_pool::BackgroundPool;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use std::result::Result::Ok;
use std::sync::mpsc::channel;
use std::time::Duration;

#[test]
fn wait_timeout_returns_future_then_succeeds() {
    let pool = BackgroundPool::new("w", 1).unwrap();
    let (tx, rx) = channel::<()>();
    let f = pool
        .submit(move || {
            rx.recv().unwrap();
            9
        })
        .unwrap();
    let f = f.wait_timeout(Duration::from_millis(20)).err().unwrap();
    assert!(!f.is_done());
    tx.send(()).unwrap();
    assert_eq!(f.wait_timeout(Duration::from_secs(10)).ok().unwrap(), Ok(9));
}
