use crate::d::background_pool::BackgroundPool;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use std::clone::Clone;
use std::mem::drop;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn drop_runs_dropped_future_jobs() {
    let count = Arc::new(AtomicUsize::new(0));
    {
        let pool = BackgroundPool::new("d", 1).unwrap();
        for _ in 0..10 {
            let c = Arc::clone(&count);
            drop(pool.submit(move || c.fetch_add(1, SeqCst)).unwrap());
        }
    }
    assert_eq!(count.load(Ordering::SeqCst), 10);
}
