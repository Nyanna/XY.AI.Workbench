#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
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
