#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::seg::Seg;
use std::vec::Vec;

pub(crate) struct FusedSpec {
        pub(crate) segs: Vec<Seg>,
        pub(crate) ring_cap: u32,
        pub(crate) head: u32,
        pub(crate) order: Vec<u32>,
        pub(crate) query_len: u32,
    }
