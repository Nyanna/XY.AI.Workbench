use crate::d::background_pool::BackgroundPool;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use std::clone::Clone;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::sleep;

#[test]
fn shutdown_drains_and_rejects() {
    let pool = BackgroundPool::new("s", 2).unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    for _ in 0..50 {
        let c = Arc::clone(&count);
        let _ = pool.submit(move || {
            sleep(Duration::from_millis(1));
            c.fetch_add(1, SeqCst);
        });
    }
    pool.shutdown();
    pool.shutdown();
    assert_eq!(count.load(Ordering::SeqCst), 50);
    assert!(matches!(pool.submit(|| 1), Err(PoolError::ShutDown)));
}
