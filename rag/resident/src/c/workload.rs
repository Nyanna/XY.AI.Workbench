use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
use crate::a::workload_config::WorkloadConfig;

pub(crate) struct Workload {
    pub(crate) config: WorkloadConfig,
    pub(crate) source: RamSource,
    pub(crate) queries: QueryBatch,
}
