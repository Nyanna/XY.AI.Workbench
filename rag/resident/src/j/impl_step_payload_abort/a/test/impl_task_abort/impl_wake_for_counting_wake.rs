use crate::j::impl_step_payload_abort::a::impl_task_abort::tests::counting_wake::CountingWake;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::task::Wake;
use std::sync::atomic::Ordering::SeqCst;

impl Wake for CountingWake {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, SeqCst);
    }
}
