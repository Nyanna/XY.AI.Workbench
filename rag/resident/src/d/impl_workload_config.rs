use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;

impl Workload {
    pub(crate) fn config(&self) -> &WorkloadConfig {
        &self.config
    }
}
