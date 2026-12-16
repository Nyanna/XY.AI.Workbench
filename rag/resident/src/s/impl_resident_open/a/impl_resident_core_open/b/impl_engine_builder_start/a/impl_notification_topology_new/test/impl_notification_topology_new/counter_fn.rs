use crate::a::wake_wake::WakeWake;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

pub(crate) fn counter() -> (Arc<AtomicUsize>, WakeWake) {
    let count = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&count);
    let wake: WakeWake = Arc::new(move || {
        c.fetch_add(1, Ordering::SeqCst);
    });
    (count, wake)
}
