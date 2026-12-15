use crate::a::batch_limit::BatchLimit;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::chunk_struct::Chunk;
use crate::c::claim_queue::ClaimQueue;
use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::cpu_runner_processor::CpuRunnerProcessor;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::expand_struct::Expand;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::feed::Feed;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::g::iteration_outcome::IterationOutcome;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::g::lane_pool::LanePool;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::lane_set_error::LaneSetError;
use crate::d::lease_resource::LeaseResource;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::meta::Meta;
use crate::c::mock_event_control::MockEventControl;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::no_planner::NoPlanner;
use crate::c::notification_topology::NotificationTopology;
use crate::a::notifier_worker::NotifierWorker;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::c::resource::Resource;
use crate::e::resource_exec::ResourceExec;
use crate::a::resource_kind::ResourceKind;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::c::ticket::Ticket;
use crate::i::worker_loop::WorkerLoop;
use crate::d::worker_pool::WorkerPool;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::meta_fn::meta;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::receive::receive;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::worked::worked;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::From;
use std::convert::TryFrom;
use std::default::Default;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation::CpuClaim;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation::CpuRun;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation::GpuRun;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation::Write;
use std::sync::mpsc::channel;
use std::thread::current;

#[test]
fn processor_workers_overlap_a_blocking_cpu_batch_with_gpu_completion_and_pull() {
    let processor = Processor::<
        (),
        (),
        (),
        Meta,
        Chunk,
        (),
        (),
        NoPlanner,
    >::new(NoPlanner);
    let shared = Arc::clone(processor.ops_queue_arc(Shared));
    let first = shared.push(meta(Any, 1), Chunk(1));
    let second = shared.push(meta(Any, 2), Chunk(2));
    let wake = Arc::new(OnceLock::<NotifierWorker>::new());
    let wake_on_event = Arc::clone(&wake);
    let topology = NotificationTopology::new(
        1,
        Arc::new(move || {
            if let Some(notifier) = wake_on_event.get() {
                notifier.notify();
            }
        }),
    );
    let notifier = topology.notifier(0).unwrap();
    let completion = Arc::new(GpuCompletion::new(notifier.clone()));
    let (events, rx) = channel();
    let (resume, resume_rx) = channel();
    let runner = Arc::new(CpuRunnerProcessor {
        events: events.clone(),
        resume: Mutex::new(resume_rx),
    });
    let cpu = CpuLaneResource::new(
            LaneResourceConfig {
                own: Arc::clone(processor.ops_queue_arc(QueueKind::Cpu)),
                shared: Some(Arc::clone(&shared)),
                filter: Arc::new(|_| true),
                completion: None,
                limit: Tasks(1),
                notifier,
                kind: Encoder,
                device: DeviceHandle::CpuHandle,
            },
            LanePool::new(
                LaneConfig::preset(Query, DeviceHandle::CpuHandle),
                Duration::from_secs(30),
            ),
            Arc::new(AtomicUsize::new(0)),
            runner,
        )
        .unwrap();
    let pending = Arc::new(Mutex::new(None::<ClaimQueue<Meta, Chunk, (), ()>>));
    let (third_tx, third_rx) = channel();
    let notifier = processor
        .start_workers(
            PoolConfig {
                min_workers: 1,
                max_workers: Some(1),
            },
            true,
            |_| {
                let gpu_queue = Arc::clone(&shared);
                let gpu_pending = Arc::clone(&pending);
                let gpu_events = events.clone();
                let gpu_completion = Arc::clone(&completion);
                let gpu_feed = Feed(move || {
                    let mut pending = gpu_pending.lock().unwrap();
                    if pending.is_some() {
                        return IterationOutcome::default();
                    }
                    let Some(mut claim) = gpu_queue.take_where(|meta| meta.1 != 2) else {
                        return IterationOutcome::default();
                    };
                    let id = claim.take_payload().unwrap().0;
                    let (event, control) = Event::mock();
                    let lane = Lane::new(
                        LaneConfig::preset(Query, DeviceHandle::CpuHandle),
                        None,
                    );
                    let callback = gpu_completion.submit(lane, event, u64::from(id));
                    *pending = Some(claim);
                    gpu_events
                        .send(
                            GpuRun(
                                id,
                                current().id(),
                                control,
                                callback,
                            ),
                        )
                        .unwrap();
                    worked()
                });
                let gpu_pending = Arc::clone(&pending);
                let gpu_events = events.clone();
                let next = Arc::clone(&shared);
                let third_tx = third_tx.clone();
                let finish_gpu = move |finished: FinishedLane| {
                    let id = u32::try_from(finished.tag).unwrap();
                    finished.result.unwrap();
                    gpu_pending.lock().unwrap().take().unwrap().complete(Ok(()));
                    gpu_events
                        .send(Write(id, current().id()))
                        .unwrap();
                    if id == 1 {
                        third_tx
                            .send(
                                next.push(meta(Any, 3), Chunk(3)),
                            )
                            .unwrap();
                    }
                };
                let cpu_queue = Arc::clone(&shared);
                let cpu = Arc::clone(&cpu);
                let cpu_events = events.clone();
                let cpu_feed = Feed(move || {
                    let Some(claim) = cpu_queue.take_where(|meta| meta.1 == 2) else {
                        return IterationOutcome::default();
                    };
                    cpu_events
                        .send(
                            CpuClaim(claim.meta().1, current().id()),
                        )
                        .unwrap();
                    cpu.execute(
                        claim,
                        LeaseResource {
                            handle: Arc::clone(&cpu),
                            resource: None,
                        },
                    );
                    worked()
                });
                WorkerLoop::new(
                    Arc::clone(&completion),
                    Box::new(finish_gpu),
                    vec![Box::new(gpu_feed)],
                    vec![Box::new(cpu_feed)],
                    Box::new(Expand(|_: &[ResourceKind]| false)),
                )
            },
        )
        .unwrap();
    assert!(wake.set(notifier.clone()).is_ok());
    notifier.notify();
    let mut initial = [receive(&rx), receive(&rx), receive(&rx)];
    initial
        .sort_by_key(|event| match event {
            GpuRun(..) => 0,
            CpuClaim(..) => 1,
            CpuRun(..) => 2,
            Write(..) => 3,
        });
    let [gpu, cpu_claim, cpu_run] = initial;
    let GpuRun(1, gpu_worker, control, callback) = gpu else {
        panic!("GPU did not pull the first batch")
    };
    let CpuClaim(2, cpu_worker) = cpu_claim else {
        panic!("CPU did not pull while GPU was busy")
    };
    assert!(matches!(cpu_run, Observation::CpuRun(2, worker) if worker == cpu_worker));
    let ids = processor.pool.lock().unwrap().as_ref().unwrap().worker_ids.clone();
    assert_eq!(ids, [gpu_worker, cpu_worker]);
    assert_ne!(gpu_worker, cpu_worker);
    assert_eq!(first.state(), StateQueue::Running);
    assert_eq!(second.state(), StateQueue::Running);
    control.complete();
    callback.fire();
    assert!(
        matches!(receive(& rx), Observation::Write(1, worker) if worker == gpu_worker)
    );
    let GpuRun(3, worker, control, callback) = receive(&rx) else {
        panic!("next GPU batch did not start")
    };
    assert_eq!(worker, gpu_worker);
    let third = receive(&third_rx);
    assert_eq!(second.state(), StateQueue::Running);
    control.complete();
    callback.fire();
    assert!(
        matches!(receive(& rx), Observation::Write(3, worker) if worker == gpu_worker)
    );
    resume.send(()).unwrap();
    assert!(
        matches!(receive(& rx), Observation::Write(2, worker) if worker == cpu_worker)
    );
    processor.stop_workers();
    assert!(rx.try_recv().is_err());
    assert!(shared.is_empty());
    for ticket in [first, second, third] {
        assert_eq!(ticket.state(), StateQueue::Succeeded);
    }
}
