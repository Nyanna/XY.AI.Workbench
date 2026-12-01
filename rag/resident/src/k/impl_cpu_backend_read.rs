use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::h::inner_cpu::InnerCpu;
use crate::b::region_handle::RegionHandle;
use std::result::Result;

impl CpuBackend {
    /// Reads `dst.len()` bytes at `offset` inside `region`; any violated bound or liveness check is `StaleRegion`.
    pub(crate) fn read(
        &self,
        region: &RegionHandle,
        offset: u64,
        dst: &mut [u8],
    ) -> Result<(), BackendErrorMemory> {
        let region = self.inner.resolve(region)?;
        self.inner.read(&region, offset, dst)
    }
}
