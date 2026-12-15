use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::e::timing_mark::TimingMark;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Range;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

/// Implemented by the GPU binding. Holds the documents in F32 and F16 on the device.
pub(crate) trait GpuRig: Send + Sync {
    /// Parameters for `dense_dot`: the first `n_queries` workload queries (F32), a slot ring over
    /// `slots`, and an output of `n_queries * slots.len()` floats (index `q * slots.len() + s`).
    fn kernel_params(
        &self,
        dtype: DTypeD,
        n_queries: usize,
        slots: Range<u32>,
    ) -> Result<KernelParams, String>;
    /// Polls the doorbell, closes completed batches and returns the acknowledged batch count.
    fn ack_completed(&self) -> Result<u64, String>;
    /// Enqueues `bytes` of cache-flush work on the lane's stream; the event covers it.
    fn flush_cache(&self, lane: &mut Lane, bytes: u64) -> Result<Event, String>;
    /// Records a time mark on the lane's stream.
    fn mark(&self, lane: &Lane) -> Result<TimingMark, String>;
    /// GPU time between two marks in ns; valid once `end.event` has completed.
    fn elapsed_ns(&self, start: &TimingMark, end: &TimingMark) -> Result<f64, String>;
    /// Scores of the last launch over the full slot range (`q * docs + d`).
    fn read_scores(&self, n_queries: usize) -> Result<Vec<f32>, String>;
}
