use crate::d::bench_error::BenchError;
use crate::a::d_type::DType;
use crate::d::event::Event;
use crate::k::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::GPU_FLUSH_BYTES;
use crate::f::gpu_rig::GpuRig;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use crate::e::timing_mark::TimingMark;
use crate::c::workload::Workload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::done_event::done_event;
use std::clone::Clone;
use std::convert::From;
use std::ops::Deref;
use std::ops::DerefMut;
use std::ops::Range;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::vec::Vec;

impl GpuRig for MockRig {
    fn ack_completed(&self) -> Result<u64, String> {
        self.acks.fetch_add(1, Ordering::SeqCst);
        if self.ack_nothing.load(Ordering::SeqCst) {
            return Ok(0);
        }
        Ok(self.launcher.launches.load(Ordering::SeqCst) as u64)
    }

    fn elapsed_ns(&self, start: &TimingMark, end: &TimingMark) -> Result<f64, String> {
        assert!(end.id > start.id);
        Ok(self.ns_per_slot * f64::from(*self.last_slots.lock().unwrap()))
    }

    fn flush_cache(&self, _lane: &mut Lane, bytes: u64) -> Result<Event, String> {
        assert_eq!(bytes, GPU_FLUSH_BYTES);
        if let Some(cause) = self.fail_flush.lock().unwrap().clone() {
            return Err(cause);
        }
        self.flushes.fetch_add(1, Ordering::SeqCst);
        Ok(done_event())
    }

    fn kernel_params(
        &self,
        dtype: DType,
        n_queries: usize,
        slots: Range<u32>,
    ) -> Result<KernelParams, String> {
        if let Some(cause) = self.fail_params.lock().unwrap().clone() {
            return Err(cause);
        }
        *self.last_slots.lock().unwrap() = slots.end - slots.start;
        self.calls.lock().unwrap().push((dtype, n_queries, slots.clone()));
        Ok(KernelParams {
            slots_addr: 0x1000,
            segments_addr: 0x2000,
            query_addr: 0x3000,
            out_addr: 0x4000,
            completed_addr: 0x5000,
            block_ctr_addr: 0x6000,
            ring_cap: 64,
            head: slots.start,
            tail: slots.end,
            segment_count: 1,
            query_len: n_queries as u32,
            _reserved: 0,
        })
    }

    fn mark(&self, _lane: &Lane) -> Result<TimingMark, String> {
        Ok(TimingMark {
            event: done_event(),
            id: self.marks.fetch_add(1, Ordering::SeqCst),
        })
    }

    fn read_scores(&self, n_queries: usize) -> Result<Vec<f32>, String> {
        if let Some(scores) = self.scores.lock().unwrap().clone() {
            return scores;
        }
        self.reference.reference_scores(n_queries).map_err(|e| e.to_string())
    }
}
