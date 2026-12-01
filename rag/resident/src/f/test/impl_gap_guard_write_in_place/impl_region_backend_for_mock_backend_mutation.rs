use crate::a::access_error::AccessError;
#[cfg(test)]
use crate::f::impl_gap_guard_write_in_place::tests::mock_backend_mutation::MockBackendMutation;
use crate::b::region_backend::RegionBackend;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;

impl RegionBackend for MockBackendMutation {
    fn len(&self) -> usize {
        self.data.lock().unwrap().len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        let d = self.data.lock().unwrap();
        dst.copy_from_slice(&d[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        let mut d = self.data.lock().unwrap();
        d[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
