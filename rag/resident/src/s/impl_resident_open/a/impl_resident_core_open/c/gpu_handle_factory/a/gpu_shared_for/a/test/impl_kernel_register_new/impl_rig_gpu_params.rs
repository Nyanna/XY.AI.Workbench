#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use crate::a::kernel_params::KernelParams;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::table::Table;
use std::option::Option;

impl<const DIM: usize> RigGpu<DIM> {
    pub(crate) fn params(
            &self,
            ring: &DevBuf,
            table: Option<&Table>,
            query: &DevBuf,
            out: &DevBuf,
            (ring_cap, head, total, query_len): (u32, u32, u32, u32),
        ) -> KernelParams {
            KernelParams {
                slots_addr: ring.addr(),
                segments_addr: table.map_or(0, |t| t.table.addr()),
                query_addr: query.addr(),
                out_addr: out.addr(),
                completed_addr: self.completed_dev,
                block_ctr_addr: self.block_ctr.addr(),
                ring_cap,
                head,
                tail: head.wrapping_add(total),
                segment_count: table.map_or(0, |t| t.count),
                query_len,
                _reserved: 0,
            }
        }
}
