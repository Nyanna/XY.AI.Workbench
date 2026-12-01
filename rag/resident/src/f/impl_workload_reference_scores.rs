use crate::d::bench_error::BenchError;
use crate::b::cpu_compute_error::CpuComputeError;
use crate::b::doc_source::DocSource;
use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::c::scan_slots::scan_slots;
use std::iter::Iterator;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Workload {
    pub(crate) fn reference_scores(&self, n_queries: usize) -> Result<Vec<f32>, BenchError> {
        self.check_count(n_queries)?;
        let docs = self.config.docs;
        let seg = self.segment();
        let query_data: Vec<&[f32]> = (0..n_queries)
            .map(|i| self.queries.data(i).unwrap_or(&[]))
            .collect();
        let slots: Vec<Option<&[f32]>> = (0..docs)
            .map(|i| self.source.slot_vectors(seg, SlotKernel(i as u32)))
            .collect();
        Ok(scan_slots(&query_data, &slots, 0..docs, self.config.dim)?)
    }
}
