use crate::c::access_region::AccessRegion;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::i::cpu_region_access::CpuRegionAccess;
use crate::h::inner_cpu::InnerCpu;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::convert::TryFrom;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::b::backend_error_memory::BackendErrorMemory::StaleRegion;

impl CpuBackend {
    /// Uniform byte access to `region`; `StaleRegion` if the region is not live.
    pub(crate) fn access(&self, region: &RegionHandle) -> Result<AccessRegion, BackendErrorMemory> {
        let region = self.inner.resolve(region)?;
        let len = usize::try_from(region.len()).map_err(|_| StaleRegion)?;
        Ok(
            AccessRegion::new(
                Arc::new(CpuRegionAccess {
                    inner: Arc::clone(&self.inner),
                    region,
                    len,
                }),
            ),
        )
    }
}
