#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;
use std::vec::Vec;

pub(crate) struct Table {
        pub(crate) table: DevBuf,
        pub(crate) count: u32,
        pub(crate) _keep: Vec<DevBuf>,
    }
