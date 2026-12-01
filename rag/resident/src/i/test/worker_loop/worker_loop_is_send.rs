use crate::h::feed_step::FeedStep;
#[cfg(test)]
use crate::i::worker_loop::tests::no_exec::NoExec;
use crate::h::op_meta::OpMeta;
use crate::g::subengine_loop::SubengineLoop;
use crate::i::worker_loop::WorkerLoop;
use std::marker::Send;
use std::sync::Arc;

#[test]
fn worker_loop_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<WorkerLoop>();
    assert_send::<Arc<SubengineLoop<OpMeta, (), NoExec>>>();
    fn assert_feed<T: FeedStep>() {}
    assert_feed::<Arc<SubengineLoop<OpMeta, (), NoExec>>>();
}
