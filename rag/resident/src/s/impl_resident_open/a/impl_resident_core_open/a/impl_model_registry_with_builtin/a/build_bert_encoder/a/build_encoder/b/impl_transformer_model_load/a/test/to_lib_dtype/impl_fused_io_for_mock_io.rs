use crate::a::d_type::DTypeD;
use crate::c::fused_io::FusedIo;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::mock_io::MockIo;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;

impl FusedIo for MockIo {
    fn alloc_scores(&self, bytes: u64) -> Result<RegionHandle, String> {
        self.alloc_bytes.lock().unwrap().push(bytes);
        if self.fail_alloc {
            return Err("alloc failed".into());
        }
        Ok(self.fresh())
    }

    fn read_scores(&self, _r: RegionHandle, n: usize) -> Result<Vec<f32>, String> {
        assert_eq!(n, self.scores.len());
        Ok(self.scores.clone())
    }

    fn release(&self, region: RegionHandle) {
        self.released.lock().unwrap().push(region);
    }

    fn upload_queries(
        &self,
        _q: &[&[f32]],
        _dim: usize,
        _p: DTypeD,
    ) -> Result<RegionHandle, String> {
        self.uploads.fetch_add(1, SeqCst);
        if self.fail_upload {
            return Err("upload failed".into());
        }
        Ok(self.fresh())
    }
}
