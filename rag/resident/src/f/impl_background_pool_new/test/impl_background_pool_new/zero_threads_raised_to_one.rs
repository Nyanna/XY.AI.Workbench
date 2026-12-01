use crate::d::background_pool::BackgroundPool;
use crate::a::pool_error::PoolError;

#[test]
fn zero_threads_raised_to_one() {
    let pool = BackgroundPool::new("z", 0).unwrap();
    assert_eq!(pool.thread_count(), 1);
}
