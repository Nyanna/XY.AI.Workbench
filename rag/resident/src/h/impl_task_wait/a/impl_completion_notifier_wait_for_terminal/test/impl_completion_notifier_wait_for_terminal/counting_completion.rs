#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use std::clone::Clone;
use std::convert::From;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::task::Waker;

pub(crate) fn countingCompletion() -> (Arc<CountWaker>, Waker) {
    let c = Arc::new(CountWaker(AtomicUsize::new(0)));
    (c.clone(), Waker::from(c))
}
