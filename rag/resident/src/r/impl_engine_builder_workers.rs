use crate::q::engine_builder::EngineBuilder;
use crate::a::pool_config::PoolConfig;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Optional. Default: `PoolConfig { min_workers: 1, max_workers: None }`.
    pub(crate) fn workers(mut self, cfg: PoolConfig) -> Self {
        self.workers = Some(cfg);
        self
    }
}

#[cfg(test)]
#[path = "test/impl_engine_builder_workers.rs"]
mod tests;
