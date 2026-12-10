use crate::a::notifier_worker::NotifierWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::panicky::Panicky;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::d::worker_pool::WorkerPool;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::cfg_worker::cfgWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::wait_until_worker::wait_untilWorker;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

#[test]
fn panic_in_run_once_keeps_worker_alive() {
    let src = Arc::new(Panicky {
        calls: AtomicU64::new(0),
    });
    let p = WorkerPool::start(cfgWorker(1, Some(1)), src.clone()).unwrap();
    wait_untilWorker(|| src.calls.load(Ordering::SeqCst) >= 2);
    p.notifier().notify();
    wait_untilWorker(|| src.calls.load(Ordering::SeqCst) >= 3);
}
