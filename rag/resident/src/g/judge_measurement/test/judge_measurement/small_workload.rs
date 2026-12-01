use crate::d::bench_error::BenchError;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;

pub(crate) fn small_workload() -> Workload {
    Workload::build(WorkloadConfig {
            seed: 3,
            docs: 40,
            dim: 8,
            max_queries: 6,
            top_k: 3,
        })
        .unwrap()
}
