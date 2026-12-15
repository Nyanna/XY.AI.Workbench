use crate::i::cpu_backend::CpuBackend;
use crate::h::inner_cpu::InnerCpu;
use crate::a::mem_info::MemInfo;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for CpuBackend {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let info = self.inner.sums();
        f.debug_struct("CpuBackend")
            .field("free", &info.free)
            .field("total", &info.total)
            .finish()
    }
}
