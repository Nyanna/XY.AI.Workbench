use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::i::dense_measure::DenseMeasure;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::a::kernel_params::KernelParams;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::rows_gpu::ROWSGpu;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_entry::SegmentEntry;
use crate::b::encode_segment_table::encode_segment_table::encode_segment_table;
use half::f16;
use std::convert::From;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

impl DenseMeasure {
    pub(crate) fn new(
        lane: Lane,
        kernels: Arc<KernelRegister>,
        workspace: Arc<GpuWorkspace>,
        dim: usize,
    ) -> Result<Self, String> {
        let slots = 64;
        let query = slots + ROWSGpu * 4;
        let output = query + dim * 4;
        let counters = (output + ROWSGpu * 4 + 7) & !7;
        let rows = counters + 16;
        let len = rows + ROWSGpu * dim * 2;
        let region = workspace.allocate_bytes(len)?;
        let base = workspace.base + region.offset();
        let table = encode_segment_table(
            &[
                SegmentEntry {
                    base: base + rows as u64,
                    lens_addr: 0,
                    stride_bytes: (dim * 2) as u64,
                    first_slot: 0,
                    slot_count: ROWSGpu as u32,
                    pad_len: 1,
                    _reserved: 0,
                },
            ],
        );
        let mut bytes = vec![0; len];
        bytes[..table.len()].copy_from_slice(&table);
        let mut expected = [0.0; ROWSGpu];
        for (r, score) in expected.iter_mut().enumerate() {
            let at = slots + r * 4;
            bytes[at..at + 4].copy_from_slice(&(r as u32).to_le_bytes());
            let mut reference = 0.0f64;
            for i in 0..dim {
                let q = (((i * 13 + 19) % 97) as f32 - 48.0)
                    / (97.0 * (dim as f32).sqrt());
                let at = query + i * 4;
                bytes[at..at + 4].copy_from_slice(&q.to_le_bytes());
                let value = (((i * 17 + r * 23) % 127) as f32 - 63.0)
                    / (127.0 * (dim as f32).sqrt());
                let h = f16::from_f32(value);
                let at = rows + (r * dim + i) * 2;
                bytes[at..at + 2].copy_from_slice(&h.to_bits().to_le_bytes());
                reference += f64::from(q) * f64::from(h.to_f32());
            }
            *score = reference as f32;
        }
        if let Err(error) = workspace.region.write(region.offset() as usize, &bytes) {
            workspace.release(region);
            return Err(format!("uploading CUDA calibration fixture: {error}"));
        }
        let params = KernelParams {
            slots_addr: base + slots as u64,
            segments_addr: base,
            query_addr: base + query as u64,
            out_addr: base + output as u64,
            completed_addr: base + counters as u64 + 8,
            block_ctr_addr: base + counters as u64,
            ring_cap: ROWSGpu as u32,
            head: 0,
            tail: ROWSGpu as u32,
            segment_count: 1,
            query_len: 1,
            _reserved: 0,
        };
        Ok(Self {
            lane: Mutex::new(lane),
            kernels,
            workspace,
            region,
            params,
            expected,
            offsets: [output, counters],
            dim,
            in_flight: AtomicBool::new(false),
        })
    }
}
