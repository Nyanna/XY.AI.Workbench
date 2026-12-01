use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::a::pull_filter::PullFilter;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::b::subengine_notifier::SubengineNotifier;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct LaneResourceConfig<M, P> {
    pub(crate) own: Arc<Queue<M, P, (), ()>>,
    pub(crate) shared: Option<Arc<Queue<M, P, (), ()>>>,
    pub(crate) filter: PullFilter<M>,
    /// `Some` for GPU lane resources: launched batches are tracked here.
    pub(crate) completion: Option<Arc<GpuCompletion>>,
    pub(crate) limit: BatchLimit,
    pub(crate) notifier: SubengineNotifier,
    pub(crate) kind: ResourceKind,
    pub(crate) device: DeviceHandle,
}
