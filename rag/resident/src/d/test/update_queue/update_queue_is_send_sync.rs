use crate::d::update_queue::UpdateQueue;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn update_queue_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<UpdateQueue>();
}
