use crate::a::access_error::AccessError;
use crate::g::materialize::materialize::tests::counting_materialization::CountingMaterialization;
use crate::b::region_backend::RegionBackend;
use std::convert::Into;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::a::access_error::AccessError::Backend;
use std::sync::atomic::Ordering::SeqCst;

impl RegionBackend for CountingMaterialization {
    fn len(&self) -> usize {
        self.data.lock().unwrap().len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        self.reads.fetch_add(1, SeqCst);
        if self.fail {
            return Err(Backend("boom".into()));
        }
        dst.copy_from_slice(&self.data.lock().unwrap()[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        self.data.lock().unwrap()[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
