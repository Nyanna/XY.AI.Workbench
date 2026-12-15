use crate::f::batch_executor::BatchExecutor;
use crate::g::batch_interface::BatchInterface;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::c::fused_io::FusedIo;
use crate::b::region_handle::RegionHandle;
use std::option::Option;
use std::sync::Arc;
use std::time::Duration;

pub(crate) struct FusedMaxSim<E: BatchExecutor> {
    pub(crate) device: DeviceHandle,
    pub(crate) precision: DTypeD,
    pub(crate) iface: Arc<BatchInterface<E>>,
    pub(crate) io: Arc<dyn FusedIo>,
    pub(crate) params: Option<RegionHandle>,
    pub(crate) time_budget: Duration,
}
