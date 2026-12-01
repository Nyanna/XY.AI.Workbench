use std::clone::Clone;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

/// Pool-wide wake-up channel.
#[derive(Clone)]
pub(crate) struct NotifierWorker {
    pub(crate) inner: Arc<(Mutex<u64>, Condvar)>,
}
