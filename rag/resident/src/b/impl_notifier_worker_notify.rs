use crate::a::notifier_worker::NotifierWorker;
use crate::a::lock::lock;
use std::ops::DerefMut;

impl NotifierWorker {
    pub(crate) fn notify(&self) {
        {
            let mut e = lock(&self.inner.0);
            *e = e.wrapping_add(1);
        }
        self.inner.1.notify_all();
    }
}
