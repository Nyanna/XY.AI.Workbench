#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
use crate::a::notifier_worker::NotifierWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::d::worker_pool::WorkerPool;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::cfg_worker::cfgWorker;
use std::option::Option::Some;

#[test]
fn stop_is_idempotent_and_final() {
    let p = WorkerPool::start(cfgWorker(3, Some(3)), CountingWorker::new(0)).unwrap();
    let n = p.notifier();
    assert!(p.is_running());
    p.stop();
    p.stop();
    assert!(! p.is_running());
    assert_eq!(p.worker_count(), 0);
    n.notify();
}
