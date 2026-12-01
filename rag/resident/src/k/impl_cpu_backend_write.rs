use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::h::inner_cpu::InnerCpu;
use crate::b::region_handle::RegionHandle;
use std::result::Result;

impl CpuBackend {
    /// Writes `src` at `offset` inside `region`; any violated bound or liveness check is `StaleRegion`.
    pub(crate) fn write(
        &self,
        region: &RegionHandle,
        offset: u64,
        src: &[u8],
    ) -> Result<(), BackendErrorMemory> {
        let region = self.inner.resolve(region)?;
        self.inner.write(&region, offset, src)
    }
}

#[cfg(test)]
#[path = "test/impl_cpu_backend_write.rs"]
mod tests;
