use crate::f::batch_runner::BatchRunner;
use crate::c::claim_queue::ClaimQueue;
use crate::e::cuda_backend::CudaBackend;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::f::gpu_error::GpuError;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::job_cuda::JobCuda;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::d::lease_resource::LeaseResource;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::meta_cuda::MetaCuda;
use crate::c::notification_topology::NotificationTopology;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::once_loader_cuda::OnceLoaderCuda;
use crate::d::queue::Queue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::recorder::Recorder;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::res_cuda::ResCuda;
use crate::e::resource_exec::ResourceExec;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::real_subengine::real_subengine;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::a::memory_class::MemoryClass::Ram;
use crate::a::resource_kind::ResourceKind::Scorer;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::default::Default;
use std::ops::Add;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::sleep;
use std::time::Duration;
use std::time::Instant;

#[test]
fn a_batch_runs_on_real_streams_and_finishes_through_the_stream_callback() {
    let (_backend, sub) = real_subengine();
    let woken = Arc::new(AtomicUsize::new(0));
    let w = Arc::clone(&woken);
    let topology = NotificationTopology::new(
        1,
        Arc::new(move || {
            w.fetch_add(1, SeqCst);
        }),
    );
    let notifier = topology.notifier(0).unwrap();
    let completion = Arc::new(GpuCompletion::new(notifier.clone()));
    let own: Arc<Queue<MetaCuda, JobCuda, (), ()>> = Arc::new(Queue::new());
    let runner = Arc::new(Recorder::default());
    let resource = sub
        .build_lane_resource(
            LaneResourceConfig {
                own: Arc::clone(&own),
                shared: None,
                filter: Arc::new(|_: &MetaCuda| true),
                completion: Some(Arc::clone(&completion)),
                limit: Tasks(4),
                notifier,
                kind: Scorer,
                device: Gpu(0),
            },
            Arc::clone(&runner) as Arc<dyn BatchRunner<JobCuda>>,
        )
        .unwrap();
    assert_eq!(resource.lane_count(), 2);
    let registry = Arc::new(
        ResourceRegistry::new(
            LifecycleConfig::new(
                    Duration::from_secs(60),
                    Duration::from_secs(120),
                    Duration::from_secs(5),
                )
                .unwrap(),
        ),
    );
    registry
        .register(
            "lanes".to_string(),
            Ram,
            Arc::new(OnceLoaderCuda(Mutex::new(Some(resource)))),
        )
        .unwrap();
    let now = Instant::now();
    let Started(ticket) = registry.request_init("lanes", 1, now) else {
        panic!("load not started");
    };
    ticket.run(now).unwrap();
    let lease = |registry: &ResourceRegistry<ResCuda>| -> LeaseResource<ResCuda> {
        match registry.request_init("lanes", 2, Instant::now()) {
            Ready(lease) => lease,
            _ => panic!("not ready"),
        }
    };
    let meta = MetaCuda {
        requirements: ResourceRequirements::new(
            Scorer,
            Any,
        ),
    };
    let task = own.push(meta, JobCuda);
    let claim = own.take().expect("queue is empty");
    let held = lease(&registry);
    let resource = Arc::clone(held.handle());
    resource.execute(claim, held);
    assert_eq!(runner.runs.load(SeqCst), 1);
    assert_eq!(runner.streams.load(SeqCst), 1);
    let deadline = Instant::now() + Duration::from_secs(10);
    let finished = loop {
        let mut done = completion.poll();
        if let Some(lane) = done.pop() {
            break lane;
        }
        assert!(Instant::now() < deadline, "the lane did not finish");
        sleep(Duration::from_millis(5));
    };
    assert!(resource.on_finished(finished).is_ok());
    assert_eq!(runner.collects.load(SeqCst), 1);
    assert_eq!(resource.idle_lanes(), 2);
    assert!(woken.load(SeqCst) >= 1);
    assert_eq!(
        task.state(), crate::d::impl_ticket_wait::a::state_queue::StateQueue::Succeeded
    );
}
