use crate::a::notifier_worker::NotifierWorker;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

impl NotifierWorker {
    pub(crate) fn new() -> Self {
        NotifierWorker {
            inner: Arc::new((Mutex::new(0), Condvar::new())),
        }
    }
}
