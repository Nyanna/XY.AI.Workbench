use crate::h::inner_cpu::InnerCpu;
use crate::b::region_handle::RegionHandle;
use std::sync::Arc;

pub(crate) struct CpuRegionAccess {
    pub(crate) inner: Arc<InnerCpu>,
    pub(crate) region: RegionHandle,
    pub(crate) len: usize,
}
