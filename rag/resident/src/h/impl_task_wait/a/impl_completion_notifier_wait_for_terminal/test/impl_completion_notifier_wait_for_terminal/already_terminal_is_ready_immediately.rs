use crate::d::completion_notifier::CompletionNotifier;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use crate::b::inner_completion::InnerCompletion;
use crate::c::shared_completion::SharedCompletion;
use crate::a::slot_completion::SlotCompletion;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::counting_completion::countingCompletion;
use futures::Future;
use std::boxed::Box;
use std::mem::drop;
use std::option::Option::Some;
use std::task::Context;
use std::task::Poll;

#[test]
fn already_terminal_is_ready_immediately() {
    let n = CompletionNotifier::new();
    let mut fut = Box::pin(n.wait_for_terminal(|| Some(7)));
    let (_, w) = countingCompletion();
    assert_eq!(fut.as_mut().poll(&mut Context::from_waker(&w)), Poll::Ready(7));
    drop(fut);
    assert!(n.shared.lock().slots.is_empty());
}
