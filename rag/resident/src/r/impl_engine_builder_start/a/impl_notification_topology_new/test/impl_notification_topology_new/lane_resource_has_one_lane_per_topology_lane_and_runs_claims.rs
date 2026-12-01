use crate::a::batch_key::BatchKey;
use crate::a::batch_limit::BatchLimit;
use crate::c::claim_queue::ClaimQueue;
use crate::c::cpu_error::CpuError;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::cpu_subengine_config::CpuSubengineConfig;
use crate::a::cpu_topology::CpuTopology;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::a::device_handle::DeviceHandle;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::g::gpu_completion::GpuCompletion;
use crate::a::index_id::IndexId;
use crate::e::init_request::InitRequest;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_log::JobLog;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_meta::JobMeta;
use crate::h::lane_resource::LaneResource;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::d::lease_resource::LeaseResource;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::c::notification_topology::NotificationTopology;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::a::resource_kind::ResourceKind;
use crate::a::resource_loader::ResourceLoader;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_job::ScoreJob;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::b::subengine_notifier::SubengineNotifier;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::attached_cpu::attachedCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::config_cpu::configCpu;
use crate::m::cpu_runner_fn::cpu_runner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job::job;
use crate::a::lock::lock;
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
fn lane_resource_has_one_lane_per_topology_lane_and_runs_claims() {
    let rows = vec![(1, vec![1.0; DIMCpu]), (2, vec![0.5; DIMCpu])];
    let (_dir, sub, id) = attachedCpu(&rows);
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let own: Arc<Queue<JobMeta, ScoreJob, (), ()>> = Arc::new(Queue::new());
    let make_cfg = |device| LaneResourceConfig {
        own: Arc::clone(&own),
        shared: None,
        filter: Arc::new(|_: &JobMeta| true),
        completion: None,
        limit: BatchLimit::Tasks(4),
        notifier: topology.notifier(0).unwrap(),
        kind: ResourceKind::Scorer,
        device,
    };
    let runner = cpu_runner::<ScoreJob>(Arc::clone(&sub));
    assert!(
        matches!(sub.lane_resource(make_cfg(DeviceHandle::Gpu(0)), Arc::clone(& runner)),
        Err(CpuError::InvalidConfig(_)))
    );
    let resource = sub.lane_resource(make_cfg(DeviceHandle::Cpu), runner).unwrap();
    assert_eq!(resource.lane_count(), sub.topology().lane_count());
    assert_eq!(resource.idle_lanes(), 4);
    let log: JobLog = Arc::new(Mutex::new(Vec::new()));
    let meta = || JobMeta {
        key: Some(BatchKey("k".to_string())),
        requirements: ResourceRequirements::new(
            ResourceKind::Scorer,
            crate::a::execution_environment::ExecutionEnvironment::Any,
        ),
    };
    let tickets: Vec<_> = (1..=3)
        .map(|i| own.push(meta(), job(i, &id, &log, Some("k"))))
        .collect();
    let registry = Arc::new(ResourceRegistry::new(configCpu().lifecycle));
    struct Once(Mutex<Option<Arc<LaneResource<JobMeta, ScoreJob>>>>);
    impl crate::a::resource_loader::ResourceLoader<
        LaneResource<JobMeta, ScoreJob>,
    > for Once {
        fn load(&self) -> Result<LaneResource<JobMeta, ScoreJob>, String> {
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
    assert_eq!(resource.idle_lanes(), 4);
}
