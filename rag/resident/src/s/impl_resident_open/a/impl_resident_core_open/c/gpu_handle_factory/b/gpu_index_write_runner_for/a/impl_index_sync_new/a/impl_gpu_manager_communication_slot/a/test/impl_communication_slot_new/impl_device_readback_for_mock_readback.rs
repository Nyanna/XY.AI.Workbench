use crate::a::addr::Addr;
use crate::b::device_readback::DeviceReadback;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_readback::MockReadback;
use crate::a::readback_error::ReadbackError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::fill_for::fill_for;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::note::note;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl DeviceReadback for MockReadback {
    fn read_back(&self, addr: Addr, dst: &mut [u8]) -> Result<(), ReadbackError> {
        note(&self.log, format!("read {:#x} {}", addr.0, dst.len()));
        if self.failing.lock().unwrap().contains(&addr.0) {
            return Err(ReadbackError("boom".into()));
        }
        dst.fill(fill_for(addr));
        Ok(())
    }
}
