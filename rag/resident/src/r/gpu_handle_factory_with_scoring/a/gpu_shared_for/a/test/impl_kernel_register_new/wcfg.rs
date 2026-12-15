use crate::a::workload_config::WorkloadConfig;

pub(crate) fn wcfg() -> WorkloadConfig {
    WorkloadConfig {
        seed: 11,
        docs: 50,
        dim: 8,
        max_queries: 6,
        top_k: 3,
    }
}
