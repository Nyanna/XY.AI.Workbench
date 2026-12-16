use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use std::vec::Vec;

pub(crate) struct Table {
        pub(crate) table: DevBuf,
        pub(crate) count: u32,
        pub(crate) _keep: Vec<DevBuf>,
    }
