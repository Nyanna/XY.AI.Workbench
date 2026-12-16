use crate::a::batch_limit::BatchLimit;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::lane::Lane;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use crate::c::notification_topology::NotificationTopology;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::q_lane::QLane;
use crate::d::queue::Queue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_lane::ResLane;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::launch::Launch::Finished;
use crate::a::resource_kind::ResourceKind::Encoder;
use std::option::Option::None;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn try_new(limit: BatchLimit, lanes: Vec<Lane>) -> Result<Arc<ResLane>, LaneSetError> {
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let cfg = LaneResourceConfig {
        own: Arc::new(QLane::new()),
        shared: None,
        filter: Arc::new(|_: &TestMetaLane| true),
        completion: None,
        limit,
        notifier: topology.notifier(0).unwrap(),
        kind: Encoder,
        device: Cpu,
    };
    ResLane::new(cfg, lanes, Arc::new(TestRunner::new(Finished)))
}
