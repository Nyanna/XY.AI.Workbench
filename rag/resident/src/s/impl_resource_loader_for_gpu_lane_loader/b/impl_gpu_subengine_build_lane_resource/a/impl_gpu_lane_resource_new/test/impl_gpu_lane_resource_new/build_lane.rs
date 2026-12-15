use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::init_request::InitRequest;
use crate::e::lane::Lane;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use crate::d::lease_resource::LeaseResource;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::c::notification_topology::NotificationTopology;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::once_loader_lane::OnceLoaderLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::q_lane::QLane;
use crate::d::queue::Queue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_lane::ResLane;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::lease_from::lease_from;
use std::clone::Clone;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;
use std::vec::Vec;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::memory_class::MemoryClass::Ram;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::e::init_request::InitRequest::Started;
use std::sync::atomic::Ordering::SeqCst;

pub(crate) fn buildLane(
    limit: BatchLimit,
    lanes: Vec<Lane>,
    runner: TestRunner,
    with_completion: bool,
) -> FxLane {
    let wakes = Arc::new(AtomicUsize::new(0));
    let w = wakes.clone();
    let topology = NotificationTopology::new(
        1,
        Arc::new(move || {
            w.fetch_add(1, SeqCst);
        }),
    );
    let notifier = topology.notifier(0).unwrap();
    let completion = with_completion
        .then(|| Arc::new(GpuCompletion::new(notifier.clone())));
    let own = Arc::new(QLane::new());
    let shared = Arc::new(QLane::new());
    let runner = Arc::new(runner);
    let cfg = LaneResourceConfig {
        own: own.clone(),
        shared: Some(shared.clone()),
        filter: Arc::new(|m: &TestMetaLane| m.allowed),
        completion: completion.clone(),
        limit,
        notifier,
        kind: Encoder,
        device: if with_completion { GpuHandle(0) } else { CpuHandle },
    };
    let res = ResLane::new(cfg, lanes, runner.clone()).unwrap();
    let config = LifecycleConfig::new(
            Duration::from_secs(60),
            Duration::from_secs(120),
            Duration::from_secs(30),
        )
        .unwrap();
    let registry = Arc::new(ResourceRegistry::new(config));
    registry
        .register(
            "lanes".to_string(),
            Ram,
            Arc::new(OnceLoaderLane(Mutex::new(Some(res)))),
        )
        .unwrap();
    let now = Instant::now();
    let Started(ticket) = registry.request_init("lanes", 1, now) else {
        panic!("load not started");
    };
    ticket.run(now).unwrap();
    let res = lease_from(&registry).handle().clone();
    FxLane {
        res,
        registry,
        own,
        shared,
        runner,
        wakes,
        completion,
    }
}
