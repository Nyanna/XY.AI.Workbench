use crate::a::pool_config::PoolConfig;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::default_max_workers::default_max_workers;
use std::option::Option::Some;

impl PoolConfig {
    pub(crate) fn for_cpu_work() -> Self {
        let workers = default_max_workers();
        Self {
            min_workers: workers,
            max_workers: Some(workers),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_pool_config_for_cpu_work.rs"]
mod tests;
