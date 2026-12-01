#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mapped_cell::MappedCell;
use std::marker::Send;

unsafe impl Send for MappedCell {}
