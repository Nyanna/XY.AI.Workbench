use crate::a::addr::Addr;
use crate::b::device_readback::DeviceReadback;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_readback::MockReadback;
use crate::a::readback_error::ReadbackError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fill_for::fill_for;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::note::note;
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
