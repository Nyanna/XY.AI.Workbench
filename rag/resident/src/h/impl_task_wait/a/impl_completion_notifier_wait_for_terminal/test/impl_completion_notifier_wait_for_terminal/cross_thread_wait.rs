use crate::d::completion_notifier::CompletionNotifier;
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::block_on::block_on;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::sleep;
use std::thread::spawn;
use std::time::Duration;

#[test]
fn cross_thread_wait() {
    let n = CompletionNotifier::new();
    let flag = Arc::new(AtomicBool::new(false));
    let (n2, f2) = (n.clone(), flag.clone());
    let t = spawn(move || {
        sleep(Duration::from_millis(20));
        f2.store(true, SeqCst);
        n2.notify_all();
    });
    let f = flag.clone();
    block_on(n.wait_for_terminal(move || f.load(SeqCst).then_some(1)));
    t.join().unwrap();
}
