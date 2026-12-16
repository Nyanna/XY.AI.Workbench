use crate::a::notifier_worker::NotifierWorker;
use crate::c::shared_worker::SharedWorker;
use std::cmp::PartialEq;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;
use std::thread;
use std::vec::Vec;

pub(crate) fn stop_and_join(shared: &SharedWorker, handles: Vec<JoinHandle<()>>) {
    shared.stop.store(true, Ordering::SeqCst);
    shared.notifier.notify();
    let me = thread::current().id();
    for h in handles {
        if h.thread().id() == me {
            continue;
        }
        let _ = h.join();
    }
}
