use crate::a::abort_step::AbortStep;
use crate::a::resource_key_type::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::finished_router::FinishedRouter;
use crate::h::lane_resource::GpuLaneResource;
use crate::h::op_meta::OpMeta;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::t::resident_engine_types::ResidentStep;
use std::sync::Arc;

pub(crate) fn gpu_aborted_router(
    registry: Arc<ResourceRegistry<GpuLaneResource<OpMeta, ResidentStep>>>,
    keys: Vec<ResourceKey>,
    devices: Arc<GpuDeviceManager>,
) -> FinishedRouter {
    Arc::new(move |mut lane| {
        let _devices = &devices;
        for key in &keys {
            let Some(resource) = registry.find(key) else { continue };
            let Some(handle) = resource.inner.lock().handle.clone() else { continue };
            if !handle.owns_tag(lane.tag) { continue; }
            match handle.abort_in_flight(lane) {
                Ok(tasks) => {
                    for mut task in tasks { task.abort_step(); }
                    return Ok(());
                }
                Err(unknown) => lane = unknown,
            }
        }
        Err(lane)
    })
}
