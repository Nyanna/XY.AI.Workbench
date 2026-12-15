use crate::a::notifier_worker::NotifierWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::c::shared_worker::SharedWorker;
use crate::a::step_worker::StepWorker;
use crate::a::stop_state::StopState;
use crate::b::work_source::WorkSource;
use crate::d::worker_pool::WorkerPool;
use crate::d::stop_and_join::stop_and_join;
use std::clone::Clone;
use std::iter::Iterator;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;
use crate::a::pool_error::PoolError::Spawn;
use crate::a::step_worker::StepWorker::Idle;
use crate::a::step_worker::StepWorker::Worked;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::Builder;

impl WorkerPool {
    pub(crate) fn start(
        cfg: PoolConfig,
        source: Arc<dyn WorkSource>,
    ) -> Result<WorkerPool, PoolError> {
        let n = cfg.effective_workers();
        let shared = Arc::new(SharedWorker {
            notifier: NotifierWorker::new(),
            stop: AtomicBool::new(false),
            source,
        });
        let mut handles = Vec::with_capacity(n);
        for index in 0..n {
            let s = Arc::clone(&shared);
            let spawned = Builder::new()
                .name(format!("rag-worker-{index}"))
                .spawn(move || worker_loopWorker(s, index));
            match spawned {
                Ok(h) => handles.push(h),
                Err(e) => {
                    stop_and_join(&shared, handles);
                    return Err(Spawn(e));
                }
            }
        }
        let worker_ids = handles.iter().map(|h| h.thread().id()).collect();
        Ok(WorkerPool {
            shared,
            count: AtomicUsize::new(n),
            worker_ids,
            state: Mutex::new(StopState {
                handles,
                started: false,
                done: false,
            }),
            finished: Condvar::new(),
        })
    }
}

pub(crate) fn worker_loopWorker(shared: Arc<SharedWorker>, index: usize) {
    loop {
        if shared.stop.load(SeqCst) {
            return;
        }
        let epoch = shared.notifier.epoch();
        let step = catch_unwind(AssertUnwindSafe(|| shared.source.run_once(index)));
        match step {
            Ok(Idle) => {
                if shared.stop.load(SeqCst) {
                    return;
                }
                shared.notifier.park_while_unchanged(epoch, &shared.stop);
            }
            Ok(Worked) | Err(_) => {}
        }
    }
}

#[cfg(test)]
#[path = "test/impl_worker_pool_start.rs"]
mod tests;
