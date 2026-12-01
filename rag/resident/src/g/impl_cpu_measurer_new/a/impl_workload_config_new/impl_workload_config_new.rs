use crate::g::impl_cpu_measurer_new::a::impl_workload_config_new::a::default_dim::DEFAULT_DIM;
use crate::g::impl_cpu_measurer_new::a::impl_workload_config_new::a::default_docs::DEFAULT_DOCS;
use crate::g::impl_cpu_measurer_new::a::impl_workload_config_new::a::default_max_queries::DEFAULT_MAX_QUERIES;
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
