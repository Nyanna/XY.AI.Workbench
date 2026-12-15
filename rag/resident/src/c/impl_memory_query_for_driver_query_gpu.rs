use crate::a::driver_query_gpu::DriverQueryGpu;
use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
use crate::a::text_gpu::textGpu;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use cudarc::driver::result::mem_get_info;

impl MemoryQuery for DriverQueryGpu {
    fn query(&self) -> Result<MemInfo, String> {
        self.ctx.bind_to_thread().map_err(textGpu)?;
        let (free, total) = mem_get_info().map_err(textGpu)?;
        Ok(MemInfo {
            free: free as u64,
            total: total as u64,
        })
    }
}
