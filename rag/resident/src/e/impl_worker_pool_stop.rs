use crate::c::shared_worker::SharedWorker;
use crate::a::stop_state::StopState;
use crate::d::worker_pool::WorkerPool;
use crate::a::lock::lock;
use crate::d::stop_and_join::stop_and_join;
use std::sync::atomic::Ordering;
use std::thread;
use std::mem::take;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::current;

impl WorkerPool {
    pub(crate) fn stop(&self) {
        let me = current().id();
        let from_worker = self.worker_ids.contains(&me);
        let handles = {
            let mut st = lock(&self.state);
            if st.started {
                if !from_worker {
                    while !st.done {
                        st = self.finished.wait(st).unwrap_or_else(|e| e.into_inner());
                    }
                }
                return;
            }
            st.started = true;
            take(&mut st.handles)
        };
        self.count.store(0, SeqCst);
        stop_and_join(&self.shared, handles);
        lock(&self.state).done = true;
        self.finished.notify_all();
    }
}
