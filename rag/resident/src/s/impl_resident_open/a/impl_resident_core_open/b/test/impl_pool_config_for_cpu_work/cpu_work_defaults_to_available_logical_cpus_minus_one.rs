use crate::a::pool_config::PoolConfig;
use std::cmp::Ord;
use std::thread;
use std::thread::available_parallelism;

#[test]
fn cpu_work_defaults_to_available_logical_cpus_minus_one() {
    let available = available_parallelism().map_or(1, |n| n.get());
    assert_eq!(PoolConfig::for_cpu_work().effective_workers(), available.saturating_sub(1).max(1));
}
