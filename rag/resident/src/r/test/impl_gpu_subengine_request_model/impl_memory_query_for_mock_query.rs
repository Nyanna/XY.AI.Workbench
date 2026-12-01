use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_query::MockQuery;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;

impl MemoryQuery for MockQuery {
    fn query(&self) -> Result<MemInfo, String> {
        Ok(MemInfo {
            free: self.free.load(Ordering::SeqCst),
            total: self.total,
        })
    }
}
