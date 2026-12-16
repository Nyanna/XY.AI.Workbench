use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::seg::Seg;
use std::vec::Vec;

pub(crate) struct FusedSpec {
        pub(crate) segs: Vec<Seg>,
        pub(crate) ring_cap: u32,
        pub(crate) head: u32,
        pub(crate) order: Vec<u32>,
        pub(crate) query_len: u32,
    }
