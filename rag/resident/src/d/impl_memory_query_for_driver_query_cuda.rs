use crate::b::device_state::DeviceState;
use crate::c::driver_query_cuda::DriverQueryCuda;
use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use cudarc::driver::result::mem_get_info;

impl MemoryQuery for DriverQueryCuda {
    fn query(&self) -> Result<MemInfo, String> {
        let state = self.state.as_ref().ok_or("the primary context is not retained")?;
        state.ctx.bind_to_thread().map_err(textCuda)?;
        let (free, total) = mem_get_info().map_err(textCuda)?;
        Ok(MemInfo {
            free: free as u64,
            total: total as u64,
        })
    }
}
