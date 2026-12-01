use crate::d::worker_pool::WorkerPool;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

pub(crate) struct SelfStopper {
    pub(crate) pool: Mutex<Option<Arc<WorkerPool>>>,
    pub(crate) done: AtomicBool,
}
