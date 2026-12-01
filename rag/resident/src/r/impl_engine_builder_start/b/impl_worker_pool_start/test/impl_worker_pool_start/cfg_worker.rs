use crate::a::pool_config::PoolConfig;
use std::option::Option;

pub(crate) fn cfgWorker(min: usize, max: Option<usize>) -> PoolConfig {
    PoolConfig {
        min_workers: min,
        max_workers: max,
    }
}
