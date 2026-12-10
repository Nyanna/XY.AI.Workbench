use crate::a::default_top_k::DEFAULT_TOP_K;
use crate::a::workload_config::WorkloadConfig;

impl WorkloadConfig {
    pub(crate) fn new(seed: u64) -> Self {
        WorkloadConfig {
            seed,
            docs: DEFAULT_DOCS,
            dim: DEFAULT_DIM,
            max_queries: DEFAULT_MAX_QUERIES,
            top_k: DEFAULT_TOP_K,
        }
    }
}

pub(crate) const DEFAULT_DIM: usize = 384;

pub(crate) const DEFAULT_DOCS: usize = 20_000;

pub(crate) const DEFAULT_MAX_QUERIES: usize = 32;
