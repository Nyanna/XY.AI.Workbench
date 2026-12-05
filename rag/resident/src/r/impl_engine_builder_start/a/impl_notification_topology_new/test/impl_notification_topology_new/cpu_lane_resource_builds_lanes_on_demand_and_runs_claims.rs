use crate::a::batch_key::BatchKey;
use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::lock::lock;
use crate::a::memory_class::MemoryClass;
use crate::a::resource_kind::ResourceKind;
use crate::a::resource_loader::ResourceLoader;
use crate::c::cpu_error::CpuError;
use crate::c::notification_topology::NotificationTopology;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::d::queue::Queue;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::init_request::InitRequest;
use crate::e::resource_exec::ResourceExec;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::m::cpu_runner_fn::cpu_runner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::attached_cpu::attachedCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::config_cpu::configCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job::job;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_log::JobLog;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_meta::JobMeta;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_job::ScoreJob;
use std::option::Option;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Instant;
use std::vec::Vec;

#[test]
fn cpu_lane_resource_builds_lanes_on_demand_and_runs_claims() {
    let rows = vec![(1, vec![1.0; DIMCpu]), (2, vec![0.5; DIMCpu])];
    let (_dir, sub, id) = attachedCpu(&rows);
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let own: Arc<Queue<JobMeta, ScoreJob, (), ()>> = Arc::new(Queue::new());
    let make_cfg = |device: DeviceHandle, completion: Option<Arc<GpuCompletion>>| {
        LaneResourceConfig {
            own: Arc::clone(&own),
            shared: None,
            filter: Arc::new(|_: &JobMeta| true),
            completion,
            limit: BatchLimit::Tasks(4),
            notifier: topology.notifier(0).unwrap(),
            kind: ResourceKind::Scorer,
            device,
        }
    };
    let runner = cpu_runner::<ScoreJob>(Arc::clone(&sub));
    assert!(
        matches!(sub.lane_resource(make_cfg(DeviceHandle::Gpu(0), None), Arc::clone(& runner)),
        Err(CpuError::InvalidConfig(_)))
    );
    let completion = Arc::new(GpuCompletion::new(topology.notifier(0).unwrap()));
    assert!(
        matches!(sub.lane_resource(make_cfg(DeviceHandle::Cpu, Some(completion)), Arc::clone(&
        runner)), Err(CpuError::InvalidConfig(_)))
    );
    let resource = sub.lane_resource(make_cfg(DeviceHandle::Cpu, None), runner).unwrap();
    assert_eq!(resource.lanes.idle_lanes(), 0);
    assert!(resource.has_capacity());
    let log: JobLog = Arc::new(Mutex::new(Vec::new()));
    let meta = || JobMeta {
        key: Some(BatchKey("k".to_string())),
        requirements: ResourceRequirements::new(
            ResourceKind::Scorer,
            ExecutionEnvironment::Any,
        ),
    };
    let tickets: Vec<_> = (1..=3)
        .map(|i| own.push(meta(), job(i, &id, &log, Some("k"))))
        .collect();
    let registry = Arc::new(ResourceRegistry::new(configCpu().lifecycle));
    struct Once(Mutex<Option<Arc<CpuLaneResource<JobMeta, ScoreJob>>>>);
    impl ResourceLoader<CpuLaneResource<JobMeta, ScoreJob>> for Once {
        fn load(&self) -> Result<CpuLaneResource<JobMeta, ScoreJob>, String> {
            let arc = lock(&self.0).take().ok_or("loaded twice")?;
            Arc::try_unwrap(arc).map_err(|_| "resource is shared".to_string())
        }
    }
    registry
        .register(
            "lanes".to_string(),
            MemoryClass::Ram,
            Arc::new(Once(Mutex::new(Some(resource)))),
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
    let resource = Arc::clone(lease.handle());
    let claim = own.take().expect("queue is empty");
    resource.execute(claim, lease);
    assert!(tickets.iter().all(| t | t.state() == StateQueue::Succeeded));
    let mut ids: Vec<u32> = lock(&log).iter().map(|(id, _, _)| *id).collect();
    ids.sort();
    assert_eq!(ids, vec![1, 2, 3]);
    assert_eq!(resource.lanes.idle_lanes(), 1);
    assert_eq!(sub.worker_load().active_workers, 0);
}
