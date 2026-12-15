use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::task::Wake;
use std::sync::atomic::Ordering::SeqCst;

impl Wake for CountWaker {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, SeqCst);
    }
}
