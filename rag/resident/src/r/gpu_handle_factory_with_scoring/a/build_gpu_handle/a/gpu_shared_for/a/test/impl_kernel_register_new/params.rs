use crate::a::kernel_params::KernelParams;

pub(crate) fn params(head: u32, tail: u32) -> KernelParams {
    KernelParams {
        slots_addr: 0x1000,
        segments_addr: 0x2000,
        query_addr: 0x3000,
        out_addr: 0x4000,
        completed_addr: 0x5000,
        block_ctr_addr: 0x6000,
        ring_cap: 64,
        head,
        tail,
        segment_count: 1,
        query_len: 3,
        _reserved: 0,
    }
}
