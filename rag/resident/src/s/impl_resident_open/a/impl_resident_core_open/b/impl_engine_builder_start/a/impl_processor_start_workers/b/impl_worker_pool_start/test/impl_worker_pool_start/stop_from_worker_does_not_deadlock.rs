use crate::a::notifier_worker::NotifierWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::self_stopper::SelfStopper;
use crate::d::worker_pool::WorkerPool;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::cfg_worker::cfgWorker;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::wait_until_worker::wait_untilWorker;
use std::clone::Clone;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

#[test]
fn stop_from_worker_does_not_deadlock() {
    let src = Arc::new(SelfStopper {
        pool: Mutex::new(None),
        done: AtomicBool::new(false),
    });
    let p = Arc::new(WorkerPool::start(cfgWorker(2, Some(2)), src.clone()).unwrap());
    *lock(&src.pool) = Some(Arc::clone(&p));
    p.notifier().notify();
    wait_untilWorker(|| src.done.load(Ordering::SeqCst));
    *lock(&src.pool) = None;
    p.stop();
    assert!(! p.is_running());
}
