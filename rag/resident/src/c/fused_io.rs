use crate::a::d_type_d::DTypeD;
use crate::b::region_handle::RegionHandle;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) trait FusedIo: Send + Sync {
    fn upload_queries(
        &self,
        queries: &[&[f32]],
        dim: usize,
        precision: DTypeD,
    ) -> Result<RegionHandle, String>;
    fn alloc_scores(&self, bytes: u64) -> Result<RegionHandle, String>;
    fn read_scores(
        &self,
        region: RegionHandle,
        f32_count: usize,
    ) -> Result<Vec<f32>, String>;
    fn release(&self, region: RegionHandle);
}
