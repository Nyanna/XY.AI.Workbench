use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_query::MockQuery;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl MemoryQuery for MockQuery {
    fn query(&self) -> Result<MemInfo, String> {
        Ok(MemInfo {
            free: self.free.load(SeqCst),
            total: self.total,
        })
    }
}
