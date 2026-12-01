use crate::d::completion_notifier::CompletionNotifier;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::block_on::block_on;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;

#[test]
fn cross_thread_wait() {
    let n = CompletionNotifier::new();
    let flag = Arc::new(AtomicBool::new(false));
    let (n2, f2) = (n.clone(), flag.clone());
    let t = thread::spawn(move || {
        thread::sleep(std::time::Duration::from_millis(20));
        f2.store(true, Ordering::SeqCst);
        n2.notify_all();
    });
    let f = flag.clone();
    block_on(n.wait_for_terminal(move || f.load(Ordering::SeqCst).then_some(1)));
    t.join().unwrap();
}
