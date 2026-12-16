use crate::a::batch_limit::BatchLimit;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::in_flight::InFlight;
use crate::e::lane::Lane;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use crate::f::lane_slot::LaneSlot;
use crate::b::load_meter::LoadMeter;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::lane_set_error::LaneSetError::InvalidLimit;
use crate::a::lane_set_error::LaneSetError::NoLanes;
use std::collections::HashMap;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::vec::Vec;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    /// Takes the lanes. Starts no threads.
    pub(crate) fn new(
        cfg: LaneResourceConfig<M, P>,
        lanes: Vec<Lane>,
        runner: Arc<dyn BatchRunner<P>>,
    ) -> Result<Arc<Self>, LaneSetError> {
        if lanes.is_empty() {
            return Err(NoLanes);
        }
        if !cfg.limit.is_valid() {
            return Err(InvalidLimit);
        }
        let slots = lanes
            .into_iter()
            .map(|lane| LaneSlot {
                lane: Mutex::new(Some(lane)),
                freed: Condvar::new(),
                busy: AtomicBool::new(false),
                meter: LoadMeter::new(cfg.kind, cfg.device, 1),
            })
            .collect();
        Ok(
            Arc::new(Self {
                own: cfg.own,
                shared: cfg.shared,
                filter: cfg.filter,
                completion: cfg.completion,
                limit: cfg.limit,
                notifier: cfg.notifier,
                kind: cfg.kind,
                device: cfg.device,
                runner,
                slots,
                in_flight: Mutex::new(HashMap::new()),
            }),
        )
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_lane_resource_new.rs"]
mod tests;
