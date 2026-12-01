use crate::b::query_batch::QueryBatch;
use crate::c::workload::Workload;

impl Workload {
    pub(crate) fn queries(&self) -> &QueryBatch {
        &self.queries
    }
}

#[cfg(test)]
#[path = "test/impl_workload_queries.rs"]
mod tests;
