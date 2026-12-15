use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_subengine::JobSubengine;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::meta_subengine::MetaSubengine;
use crate::c::notification_topology::NotificationTopology;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::b::subengine_notifier::SubengineNotifier;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use crate::a::resource_kind::ResourceKind::Scorer;

pub(crate) fn lane_cfg(
    device: DeviceHandle,
    with_completion: bool,
    limit: BatchLimit,
) -> LaneResourceConfig<MetaSubengine, JobSubengine> {
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let notifier = topology.notifier(0).unwrap();
    LaneResourceConfig {
        own: Arc::new(Queue::new()),
        shared: None,
        filter: Arc::new(|_: &MetaSubengine| true),
        completion: with_completion
            .then(|| Arc::new(GpuCompletion::new(notifier.clone()))),
        limit,
        notifier,
        kind: Scorer,
        device,
    }
}
