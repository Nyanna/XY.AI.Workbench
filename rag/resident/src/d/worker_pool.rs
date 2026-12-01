use crate::c::shared_worker::SharedWorker;
use crate::a::stop_state::StopState;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::thread::ThreadId;
use std::vec::Vec;

pub(crate) struct WorkerPool {
    pub(crate) shared: Arc<SharedWorker>,
    pub(crate) count: AtomicUsize,
    pub(crate) worker_ids: Vec<ThreadId>,
    pub(crate) state: Mutex<StopState>,
    pub(crate) finished: Condvar,
}
