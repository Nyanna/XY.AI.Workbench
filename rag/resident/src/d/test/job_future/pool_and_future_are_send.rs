use crate::d::background_pool::BackgroundPool;
use crate::d::job_future::JobFuture;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn pool_and_future_are_send() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<BackgroundPool>();
    assert_sync::<BackgroundPool>();
    assert_send::<JobFuture<i32>>();
}
