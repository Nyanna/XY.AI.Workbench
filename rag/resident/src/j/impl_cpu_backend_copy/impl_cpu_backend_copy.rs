use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::h::inner_cpu::InnerCpu;
use crate::b::region_handle::RegionHandle;
use std::result::Result;

impl CpuBackend {
    /// Copies `src.len()` bytes from the start of `src` to the start of `dst` with memmove semantics.
    pub(crate) fn copy(
        &self,
        src: &RegionHandle,
        dst: &RegionHandle,
    ) -> Result<(), BackendErrorMemory> {
        let src = self.inner.resolve(src)?;
        let dst = self.inner.resolve(dst)?;
        self.inner.copy(&src, &dst)
    }
}
