#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::d::worker_pool::WorkerPool;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::cfg_worker::cfgWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::wait_until_worker::wait_untilWorker;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn worked_loops_without_parking() {
    let src = CountingWorker::new(1000);
    let _p = WorkerPool::start(cfgWorker(1, Some(1)), src.clone()).unwrap();
    wait_untilWorker(|| src.budget.load(Ordering::SeqCst) == 0);
}
