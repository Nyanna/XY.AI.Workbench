use crate::c::max_sim_error::MaxSimError::Unavailable;
use crate::f::batch_executor::BatchExecutor;
use crate::g::batch_interface::BatchInterface;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::c::fused_io::FusedIo;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::c::max_sim_error::MaxSimError;
use crate::b::region_handle::RegionHandle;
use crate::c::has_scoring_kernel::has_scoring_kernel;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::time::Duration;

impl<E: BatchExecutor> FusedMaxSim<E> {
    pub(crate) fn new(
        device: DeviceHandle,
        precision: DTypeD,
        iface: Arc<BatchInterface<E>>,
        io: Arc<dyn FusedIo>,
        params: Option<RegionHandle>,
    ) -> Result<Self, MaxSimError> {
        if !has_scoring_kernel(device.kind(), precision) {
            return Err(
                Unavailable(
                    format!(
                        "precision {precision:?} not available on {:?}", device.kind()
                    ),
                ),
            );
        }
        Ok(FusedMaxSim {
            device,
            precision,
            iface,
            io,
            params,
            time_budget: DEFAULT_TIME_BUDGET,
        })
    }
}

pub(crate) const DEFAULT_TIME_BUDGET: Duration = Duration::from_secs(30);

#[cfg(test)]
#[path = "test/impl_fused_max_sim_new.rs"]
mod tests;
