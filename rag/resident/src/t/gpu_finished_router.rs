use crate::a::resource_key_type::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use crate::f::finished_lane::FinishedLane;
use crate::g::finished_router::FinishedRouter;
use crate::h::lane_resource::GpuLaneResource;
use crate::h::op_meta::OpMeta;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::t::resident_engine_types::ResidentStep;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;
/// Hands a finished lane to the loaded lane resource among `keys` whose batch it carries. The
/// device manager stays alive as long as the router, so the device contexts outlive every lane.
pub(crate) fn gpu_finished_router(
    registry: Arc<ResourceRegistry<GpuLaneResource<OpMeta, ResidentStep>>>,
    keys: Vec<ResourceKey>,
    devices: Arc<GpuDeviceManager>,
) -> FinishedRouter {
    Arc::new(move |mut lane: FinishedLane| {
        let _devices = &devices;
        for key in &keys {
            let Some(resource) = registry.find(key) else {
                continue;
            };
            let handle = resource.inner.lock().handle.clone();
            let Some(handle) = handle else {
                continue;
            };
            if !handle.owns_tag(lane.tag) {
                continue;
            }
            match handle.on_finished(lane) {
                Ok(()) => return Ok(()),
                Err(unknown) => lane = unknown,
            }
        }
        Err(lane)
    })
}
