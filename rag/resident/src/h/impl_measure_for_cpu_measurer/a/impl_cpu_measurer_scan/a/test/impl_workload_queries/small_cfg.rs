use crate::a::workload_config::WorkloadConfig;

pub(crate) fn small_cfg(seed: u64) -> WorkloadConfig {
    WorkloadConfig { seed, docs: 50, dim: 16, max_queries: 6, top_k: 3 }
}
