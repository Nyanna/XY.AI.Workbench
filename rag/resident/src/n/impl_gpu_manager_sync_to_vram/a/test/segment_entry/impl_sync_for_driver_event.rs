#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::driver_event::DriverEvent;
use std::marker::Sync;

unsafe impl Sync for DriverEvent {}
