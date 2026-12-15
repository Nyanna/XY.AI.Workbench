use crate::a::notifier_worker::NotifierWorker;
use crate::a::lock::lock;
use std::ops::Deref;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl NotifierWorker {
    pub(crate) fn park_while_unchanged(&self, seen: u64, stop: &AtomicBool) {
        let mut guard = lock(&self.inner.0);
        while *guard == seen && !stop.load(SeqCst) {
            guard = self.inner.1.wait(guard).unwrap_or_else(|e| e.into_inner());
        }
    }
}
