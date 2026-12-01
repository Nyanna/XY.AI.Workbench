use crate::a::notifier_worker::NotifierWorker;
use crate::a::lock::lock;
use std::ops::Deref;

impl NotifierWorker {
    pub(crate) fn epoch(&self) -> u64 {
        *lock(&self.inner.0)
    }
}
