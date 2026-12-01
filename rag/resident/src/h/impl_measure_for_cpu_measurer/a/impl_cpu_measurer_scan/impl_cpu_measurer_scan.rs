use crate::d::background_pool::BackgroundPool;
use crate::b::cpu_compute_error::CpuComputeError;
use crate::b::cpu_config::CpuConfig;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::b::doc_source::DocSource;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::a::pool_error::PoolError;
use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::c::scan_slots::scan_slots;
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::a::split_ranges::split_ranges;
use std::clone::Clone;
use std::iter::ExactSizeIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::ops::Range;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

impl CpuMeasurer {
    /// Query-major score matrix (`q * docs + d`) of the first `n` queries over all documents.
    pub(crate) fn scan(&self, n: usize) -> Result<Vec<f32>, String> {
        let docs = self.workload.config().docs;
        let ranges = split_ranges(docs, self.cfg.threads);
        let mut jobs = Vec::with_capacity(ranges.len());
        for range in &ranges {
            let workload = Arc::clone(&self.workload);
            let range = range.clone();
            let job = self
                .pool
                .submit(move || scan_range(&workload, n, range))
                .map_err(|e| e.to_string())?;
            jobs.push(job);
        }
        let mut parts: Vec<Vec<f32>> = Vec::with_capacity(jobs.len());
        let mut failure: Option<String> = None;
        for job in jobs {
            match job.wait() {
                Ok(Ok(part)) => parts.push(part),
                Ok(Err(text)) => {
                    failure.get_or_insert(text);
                }
                Err(e) => {
                    failure.get_or_insert(e.to_string());
                }
            }
        }
        if let Some(text) = failure {
            return Err(text);
        }
        if parts.len() == 1 {
            return Ok(parts.swap_remove(0));
        }
        let mut out = vec![0.0f32; n * docs];
        for (range, part) in ranges.iter().zip(&parts) {
            let len = range.len();
            for q in 0..n {
                let dst = q * docs + range.start;
                out[dst..dst + len].copy_from_slice(&part[q * len..(q + 1) * len]);
            }
        }
        Ok(out)
    }
}

pub(crate) fn scan_range(
    workload: &Workload,
    n: usize,
    range: Range<usize>,
) -> Result<Vec<f32>, String> {
    let source = workload.source();
    let segment = workload.segment();
    let mut queries: Vec<&[f32]> = Vec::with_capacity(n);
    for i in 0..n {
        queries
            .push(
                workload
                    .queries()
                    .data(i)
                    .ok_or_else(|| format!("query {i} is missing"))?,
            );
    }
    let slots: Vec<Option<&[f32]>> = range
        .map(|i| source.slot_vectors(segment, SlotKernel(i as u32)))
        .collect();
    scan_slots(&queries, &slots, 0..slots.len(), workload.config().dim)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "test/impl_cpu_measurer_scan.rs"]
mod tests;
