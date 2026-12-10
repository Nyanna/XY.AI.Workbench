use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::seg::Seg;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::table::Table;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::elem::elem;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::encode_encode::encodeEncode;
use cudarc::driver::CudaContext;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn build_table(
        ctx: &Arc<CudaContext>,
        dtype: DType,
        docs: &[Vec<f32>],
        segs: &[Seg],
    ) -> Table {
        let mut entries = Vec::new();
        let mut keep = Vec::new();
        for s in segs {
            let slots = &docs[s.first as usize..(s.first + s.count) as usize];
            let stride = slots[0].len() * elem(dtype);
            let bytes: Vec<u8> = slots.iter().flat_map(|d| encodeEncode(dtype, d)).collect();
            let buf = DevBuf::from_slice(ctx, &bytes);
            let lens_addr = match &s.lens {
                Some(l) => {
                    let b = DevBuf::from_slice(ctx, l);
                    let a = b.addr();
                    keep.push(b);
                    a
                }
                None => 0,
            };
            entries
                .push(SegmentEntry {
                    base: buf.addr(),
                    lens_addr,
                    stride_bytes: stride as u64,
                    first_slot: s.first,
                    slot_count: s.count,
                    pad_len: s.pad_len,
                    _reserved: 0,
                });
            keep.push(buf);
        }
        Table {
            table: DevBuf::from_slice(ctx, &entries),
            count: entries.len() as u32,
            _keep: keep,
        }
    }
