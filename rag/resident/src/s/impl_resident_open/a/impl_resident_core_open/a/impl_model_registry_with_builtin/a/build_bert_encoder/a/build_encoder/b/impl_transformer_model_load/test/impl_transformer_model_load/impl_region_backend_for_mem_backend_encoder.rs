use crate::a::access_error::AccessError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::mem_backend_encoder::MemBackendEncoder;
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
