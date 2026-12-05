use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::a::lane_kind::LaneKind;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::a::memory_class::MemoryClass;
use crate::a::resource_kind::ResourceKind;
use crate::b::lane_config::LaneConfig;
use crate::c::notification_topology::NotificationTopology;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::init_request::InitRequest;
use crate::f::batch_runner::BatchRunner;
use crate::g::lane_pool::LanePool;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::h::lane_resource_config::LaneResourceConfig;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_cpu::FxCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::once_loader_cpu::OnceLoaderCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::q_lane::QLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;
use std::time::Instant;

/// Loaded CPU lane resource with one task per batch, fed from `own`.
pub(crate) fn build_cpu(runner: Arc<dyn BatchRunner<TestPayload>>, active: Arc<AtomicUsize>) -> FxCpu {
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let own = Arc::new(QLane::new());
    let cfg = LaneResourceConfig {
        own: Arc::clone(&own),
        shared: None,
        filter: Arc::new(|m: &TestMetaLane| m.allowed),
        completion: None,
        limit: BatchLimit::Tasks(1),
        notifier: topology.notifier(0).unwrap(),
        kind: ResourceKind::Encoder,
        device: DeviceHandle::Cpu,
    };
    let lanes = LanePool::new(
        LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu),
        Duration::from_secs(60),
    );
    let res = CpuLaneResource::new(cfg, lanes, Arc::clone(&active), runner).unwrap();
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
            MemoryClass::Ram,
            Arc::new(OnceLoaderCpu(Mutex::new(Some(res)))),
        )
        .unwrap();
    let now = Instant::now();
    let InitRequest::Started(ticket) = registry.request_init("lanes", 1, now) else {
        panic!("load not started");
    };
    ticket.run(now).unwrap();
    let InitRequest::Ready(lease) = registry.request_init("lanes", 1, now) else {
        panic!("not ready");
    };
    let res = Arc::clone(lease.handle());
    FxCpu { res, registry, own, active }
}
