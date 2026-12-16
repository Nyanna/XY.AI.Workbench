use crate::a::batch_key::BatchKey;
use crate::c::claim_queue::ClaimQueue;
use crate::c::cpu_error::CpuError;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::k::impl_cpu_subengine_worker_load::a::cpu_load::CpuLoad;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::j::cpu_subengine::CpuSubengine;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::cpu_subengine_config::CpuSubengineConfig;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::a::device_handle::DeviceHandle;
use crate::g::gpu_completion::GpuCompletion;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_log::JobLog;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_meta::JobMeta;
use crate::g::lane_pool::LanePool;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::d::lease_resource::LeaseResource;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::c::notification_topology::NotificationTopology;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::a::resource_loader::ResourceLoader;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_job::ScoreJob;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::c::ticket::Ticket;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::attached_cpu::attachedCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::config_cpu::configCpu;
use crate::m::cpu_runner::cpu_runner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job::job;
use crate::a::lock::lock;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::a::memory_class::MemoryClass::Ram;
use crate::a::resource_kind::ResourceKind::Scorer;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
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
            limit: Tasks(4),
            notifier: topology.notifier(0).unwrap(),
            kind: Scorer,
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
        matches!(sub.lane_resource(make_cfg(Cpu, Some(completion)), Arc::clone(&
        runner)), Err(CpuError::InvalidConfig(_)))
    );
    let resource = sub.lane_resource(make_cfg(Cpu, None), runner).unwrap();
    assert_eq!(resource.lanes.idle_lanes(), 0);
    assert!(resource.has_capacity());
    let log: JobLog = Arc::new(Mutex::new(Vec::new()));
    let meta = || JobMeta {
        key: Some(BatchKey("k".to_string())),
        requirements: ResourceRequirements::new(
            Scorer,
            Any,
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
            Ram,
            Arc::new(Once(Mutex::new(Some(resource)))),
        )
        .unwrap();
    let now = Instant::now();
    let Started(ticket) = registry.request_init("lanes", 1, now) else {
        panic!("load not started");
    };
    ticket.run(now).unwrap();
    let Ready(lease) = registry.request_init("lanes", 1, now) else {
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
