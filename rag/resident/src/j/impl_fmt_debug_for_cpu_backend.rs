use crate::i::cpu_backend::CpuBackend;
use crate::h::inner_cpu::InnerCpu;
use crate::a::mem_info::MemInfo;
use std::fmt;

impl fmt::Debug for CpuBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let info = self.inner.sums();
        f.debug_struct("CpuBackend")
            .field("free", &info.free)
            .field("total", &info.total)
            .finish()
    }
}
