#[cfg(test)]
use crate::r::impl_engine_builder_start::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::d::worker_pool::WorkerPool;
#[cfg(test)]
use crate::r::impl_engine_builder_start::b::impl_worker_pool_start::impl_worker_pool_start::tests::cfg_worker::cfgWorker;
use crate::r::impl_engine_builder_start::a::impl_pool_config_effective_workers::a::default_max_workers::default_max_workers;
use std::option::Option::Some;

#[test]
fn sizing_is_clamped() {
    let p = WorkerPool::start(cfgWorker(0, Some(4)), CountingWorker::new(0)).unwrap();
    assert_eq!(p.worker_count(), 1);
    let p = WorkerPool::start(cfgWorker(10, Some(3)), CountingWorker::new(0)).unwrap();
    assert_eq!(p.worker_count(), 3);
    let p = WorkerPool::start(cfgWorker(5, Some(0)), CountingWorker::new(0)).unwrap();
    assert_eq!(p.worker_count(), 1);
    assert!(default_max_workers() >= 1);
}
