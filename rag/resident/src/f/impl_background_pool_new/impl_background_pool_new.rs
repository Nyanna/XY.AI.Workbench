use crate::d::background_pool::BackgroundPool;
use crate::a::pool_error::PoolError;
use crate::c::pool_shared::PoolShared;
use crate::b::queue_state::QueueState;
use crate::a::lock::lock;
#[cfg(target_os = "linux")]
use crate::f::impl_background_pool_new::a::lower_priority_background::lower_priorityBackground;
use std::clone::Clone;
use std::cmp::Ord;
use std::collections::VecDeque;
use std::ops::FnOnce;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::thread;
use std::vec::Vec;
use crate::a::pool_error::PoolError::Spawn;
use std::thread::Builder;

impl BackgroundPool {
    pub(crate) fn new(name: &str, threads: usize) -> Result<BackgroundPool, PoolError> {
        let threads = threads.max(1);
        let shared = Arc::new(PoolShared {
            state: Mutex::new(QueueState {
                jobs: VecDeque::new(),
                closed: false,
            }),
            cv: Condvar::new(),
        });
        let pool = BackgroundPool {
            name: name.to_string(),
            threads,
            shared,
            workers: Mutex::new(Vec::with_capacity(threads)),
        };
        for i in 0..threads {
            let s = Arc::clone(&pool.shared);
            let spawned = Builder::new()
                .name(format!("{name}-{i}"))
                .spawn(move || worker_loopBackground(s));
            match spawned {
                Ok(h) => lock(&pool.workers).push(h),
                Err(e) => {
                    pool.shutdown();
                    return Err(Spawn(e));
                }
            }
        }
        Ok(pool)
    }
}

pub(crate) fn worker_loopBackground(shared: Arc<PoolShared>) {
    lower_priorityBackground();
    loop {
        let job = {
            let mut st = lock(&shared.state);
            loop {
                if let Some(j) = st.jobs.pop_front() {
                    break Some(j);
                }
                if st.closed {
                    break None;
                }
                st = shared.cv.wait(st).unwrap_or_else(|e| e.into_inner());
            }
        };
        match job {
            Some(j) => j(),
            None => return,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_background_pool_new.rs"]
mod tests;
