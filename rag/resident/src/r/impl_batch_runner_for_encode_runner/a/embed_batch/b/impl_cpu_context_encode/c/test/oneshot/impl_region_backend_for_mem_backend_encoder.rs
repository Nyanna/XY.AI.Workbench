use crate::a::access_error::AccessError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::mem_backend_encoder::MemBackendEncoder;
use crate::b::region_backend::RegionBackend;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;

impl RegionBackend for MemBackendEncoder {
    fn len(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        let b = self.0.lock().unwrap();
        dst.copy_from_slice(&b[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        let mut b = self.0.lock().unwrap();
        b[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
