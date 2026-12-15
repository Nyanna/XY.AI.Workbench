use crate::a::batch_limit::BatchLimit;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::g::lane_pool::LanePool;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use crate::a::launch::Launch;
use crate::c::notification_topology::NotificationTopology;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::q_lane::QLane;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;
use crate::a::batch_limit::BatchLimit::Tokens;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::launch::Launch::Finished;
use crate::a::resource_kind::ResourceKind::Encoder;

#[test]
fn cpu_lane_resource_rejects_invalid_limits() {
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let build = |limit: BatchLimit| {
        let cfg = LaneResourceConfig {
            own: Arc::new(QLane::new()),
            shared: None,
            filter: Arc::new(|_: &TestMetaLane| true),
            completion: None,
            limit,
            notifier: topology.notifier(0).unwrap(),
            kind: Encoder,
            device: CpuHandle,
        };
        let lanes = LanePool::new(
            LaneConfig::preset(Query, CpuHandle),
            Duration::from_secs(60),
        );
        CpuLaneResource::new(
            cfg,
            lanes,
            Arc::new(AtomicUsize::new(0)),
            Arc::new(TestRunner::new(Finished)),
        )
    };
    let tokens = |token_budget, max_seq_len| Tokens {
        token_budget,
        max_seq_len,
        pad_token_id: 0,
    };
    assert_eq!(build(BatchLimit::Tasks(0)).err(), Some(LaneSetError::InvalidLimit));
    assert_eq!(build(tokens(0, 8)).err(), Some(LaneSetError::InvalidLimit));
    assert_eq!(build(tokens(8, 0)).err(), Some(LaneSetError::InvalidLimit));
    assert!(build(tokens(8, 8)).is_ok());
    assert!(build(BatchLimit::Tasks(1)).is_ok());
}
