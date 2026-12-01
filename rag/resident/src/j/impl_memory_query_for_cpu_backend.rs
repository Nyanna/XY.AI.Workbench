use crate::i::cpu_backend::CpuBackend;
use crate::h::inner_cpu::InnerCpu;
use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl MemoryQuery for CpuBackend {
    fn query(&self) -> Result<MemInfo, String> {
        Ok(self.inner.sums())
    }
}
