#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
use crate::a::notifier_worker::NotifierWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::d::worker_pool::WorkerPool;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::cfg_worker::cfgWorker;
use std::mem::drop;
use std::option::Option::Some;

#[test]
fn notifier_outlives_pool() {
    let p = WorkerPool::start(cfgWorker(1, Some(1)), CountingWorker::new(0)).unwrap();
    let n = p.notifier();
    let e = n.epoch();
    drop(p);
    n.notify();
    assert_ne!(n.epoch(), e);
}
