use crate::a::batch_limit::BatchLimit;
use crate::f::batch_runner::BatchRunner;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_cuda::JobCuda;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::meta_cuda::MetaCuda;
use crate::c::notification_topology::NotificationTopology;
use crate::d::queue::Queue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::recorder::Recorder;
use crate::a::resource_kind::ResourceKind;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real_subengine::real_subengine;
use std::clone::Clone;
use std::default::Default;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn lane_resources_get_streams_of_their_own() {
    let (_backend, sub) = real_subengine();
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let notifier = topology.notifier(0).unwrap();
    let build = |device: DeviceHandle| {
        sub.build_lane_resource(
            LaneResourceConfig {
                own: Arc::new(Queue::<MetaCuda, JobCuda, (), ()>::new()),
                shared: None,
                filter: Arc::new(|_: &MetaCuda| true),
                completion: Some(Arc::new(GpuCompletion::new(notifier.clone()))),
                limit: Tasks(1),
                notifier: notifier.clone(),
                kind: Scorer,
                device,
            },
            Arc::new(Recorder::default()) as Arc<dyn BatchRunner<JobCuda>>,
        )
    };
    assert!(matches!(build(DeviceHandle::CpuHandle), Err(GpuError::InvalidConfig(_))));
    let resource = build(GpuHandle(0)).unwrap();
    assert_eq!(resource.lane_count(), GpuConfig::default().worker_lanes);
    assert!(! sub.core().is_active());
}
