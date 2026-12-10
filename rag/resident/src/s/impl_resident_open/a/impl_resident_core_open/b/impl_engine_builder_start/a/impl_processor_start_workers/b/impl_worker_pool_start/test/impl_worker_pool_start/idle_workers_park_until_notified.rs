#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
use crate::a::notifier_worker::NotifierWorker;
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
use std::thread;
use std::time::Duration;

#[test]
fn idle_workers_park_until_notified() {
    let src = CountingWorker::new(0);
    let p = WorkerPool::start(cfgWorker(2, Some(2)), src.clone()).unwrap();
    wait_untilWorker(|| src.calls.load(Ordering::SeqCst) >= 2);
    thread::sleep(Duration::from_millis(50));
    let before = src.calls.load(Ordering::SeqCst);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(src.calls.load(Ordering::SeqCst), before);
    p.notifier().notify();
    wait_untilWorker(|| src.calls.load(Ordering::SeqCst) >= before + 2);
}
