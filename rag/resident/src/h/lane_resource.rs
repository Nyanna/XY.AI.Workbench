use crate::a::batch_limit::BatchLimit;
use crate::f::batch_runner::BatchRunner;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::in_flight::InFlight;
use crate::f::lane_slot::LaneSlot;
use crate::a::pull_filter::PullFilter;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::b::subengine_notifier::SubengineNotifier;
use std::collections::HashMap;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct GpuLaneResource<M, P> {
    pub(crate) own: Arc<Queue<M, P, (), ()>>,
    pub(crate) shared: Option<Arc<Queue<M, P, (), ()>>>,
    pub(crate) filter: PullFilter<M>,
    pub(crate) completion: Option<Arc<GpuCompletion>>,
    pub(crate) limit: BatchLimit,
    pub(crate) notifier: SubengineNotifier,
    pub(crate) kind: ResourceKind,
    pub(crate) device: DeviceHandle,
    pub(crate) runner: Arc<dyn BatchRunner<P>>,
    pub(crate) slots: Vec<LaneSlot>,
    pub(crate) in_flight: Mutex<HashMap<u64, InFlight<M, P>>>,
}
