#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;
use cudarc::driver::CudaContext;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::sync::Arc;

pub(crate) fn build_ring(ctx: &Arc<CudaContext>, cap: u32, head: u32, order: &[u32]) -> DevBuf {
        let mut host = vec![0xFFFF_FFF0u32; cap as usize];
        for (b, s) in order.iter().enumerate() {
            host[(head.wrapping_add(b as u32) % cap) as usize] = *s;
        }
        DevBuf::from_slice(ctx, &host)
    }
