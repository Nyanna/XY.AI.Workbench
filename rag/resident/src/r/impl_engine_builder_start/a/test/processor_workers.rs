use crate::a::batch_key::BatchKey;
use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::expand_step::ExpandStep;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::a::resource_kind::ResourceKind;
use crate::a::pool_config::PoolConfig;
use crate::a::queue_kind::QueueKind;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::b::event_error::EventError;
use crate::b::lane_config::LaneConfig;
use crate::c::claim_queue::ClaimQueue;
use crate::c::mock_event_control::MockEventControl;
use crate::c::notification_topology::NotificationTopology;
use crate::d::event::Event;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::d::lease_resource::LeaseResource;
use crate::d::queue::Queue;
use crate::e::lane::Lane;
use crate::e::resource_exec::ResourceExec;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::batch_runner::BatchRunner;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::f::idle_notice::IdleNotice;
use crate::g::gpu_completion::GpuCompletion;
use crate::g::iteration_outcome::IterationOutcome;
use crate::g::lane_pool::LanePool;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::h::feed_step::FeedStep;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::i::processor::Processor;
use crate::i::worker_loop::WorkerLoop;
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_launch::a::impl_lane_resource_park::a::completion_callback::CompletionCallback;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::sync::OnceLock;
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};
use crate::b::exec_batch::ExecBatch;
use crate::b::planned_op::PlannedOp;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use std::convert::Infallible;

struct NoPlanner;

impl TaskPlanner<(), (), (), Meta, Chunk> for NoPlanner {
    type Error = Infallible;

    fn expand(&self, _: &Task<(), (), ()>) -> Result<Vec<PlannedOp<Meta, Chunk>>, Self::Error> {
        unreachable!()
    }
}

struct Meta(ResourceRequirements, u32);
impl HasResourceRequirements for Meta {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.0
    }
}
impl BatchMeta for Meta {
    fn batch_key(&self) -> Option<BatchKey> {
        None
    }
    fn seq_lengths(&self) -> &[usize] {
        &[]
    }
}
struct Chunk(u32);
impl BatchPayload for Chunk {
    fn batch_key(&self) -> Option<BatchKey> {
        None
    }
    fn sequences(&self) -> &[Vec<u32>] {
        &[]
    }
}
struct CpuRunner {
    events: mpsc::Sender<Observation>,
    resume: Mutex<mpsc::Receiver<()>>,
}

impl BatchRunner<Chunk> for CpuRunner {
    fn run(&self, _: &mut Lane, batch: &mut ExecBatch<Chunk>) -> Launch {
        assert_eq!(batch.tasks.len(), 1);
        let id = batch.tasks[0].0;
        self.events.send(Observation::CpuRun(id, thread::current().id())).unwrap();
        receive(&self.resume.lock().unwrap());
        self.events.send(Observation::Write(id, thread::current().id())).unwrap();
        Launch::Finished
    }

    fn collect(&self, _: &mut Lane, _: ExecBatch<Chunk>, _: Result<(), EventError>) {}
}

struct Feed<F>(F);

impl<F: FnMut() -> IterationOutcome + Send> FeedStep for Feed<F> {
    fn feed(&mut self, _: Instant) -> IterationOutcome {
        (self.0)()
    }
}

struct Expand<F>(F);

impl<F: FnMut(&[ResourceKind]) -> bool + Send> ExpandStep for Expand<F> {
    fn expand_next(&mut self) -> bool {
        self.expand_with_hints(&[])
    }

    fn expand_with_hints(&mut self, hints: &[ResourceKind]) -> bool {
        (self.0)(hints)
    }
}

enum Observation {
    GpuRun(u32, ThreadId, MockEventControl, CompletionCallback),
    CpuClaim(u32, ThreadId),
    CpuRun(u32, ThreadId),
    Write(u32, ThreadId),
}

fn receive<T>(rx: &mpsc::Receiver<T>) -> T {
    rx.recv_timeout(Duration::from_secs(5)).unwrap()
}

fn meta(environment: ExecutionEnvironment, id: u32) -> Meta {
    Meta(ResourceRequirements::new(ResourceKind::Encoder, environment), id)
}

fn worked() -> IterationOutcome {
    IterationOutcome { claimed: 1, ..IterationOutcome::default() }
}

#[test]
fn processor_workers_overlap_a_blocking_cpu_batch_with_gpu_completion_and_pull() {
    let processor = Processor::<(), (), (), Meta, Chunk, (), (), NoPlanner>::new(NoPlanner);
    let shared = Arc::clone(processor.ops_queue_arc(QueueKind::Shared));
    let first = shared.push(meta(ExecutionEnvironment::Any, 1), Chunk(1));
    let second = shared.push(meta(ExecutionEnvironment::Any, 2), Chunk(2));
    let wake = Arc::new(OnceLock::<crate::a::notifier_worker::NotifierWorker>::new());
    let wake_on_event = Arc::clone(&wake);
    let topology = NotificationTopology::new(1, Arc::new(move || {
        if let Some(notifier) = wake_on_event.get() {
            notifier.notify();
        }
    }));
    let notifier = topology.notifier(0).unwrap();
    let completion = Arc::new(GpuCompletion::new(notifier.clone()));
    let (events, rx) = mpsc::channel();
    let (resume, resume_rx) = mpsc::channel();
    let runner = Arc::new(CpuRunner { events: events.clone(), resume: Mutex::new(resume_rx) });
    let cpu = CpuLaneResource::new(
        LaneResourceConfig {
            own: Arc::clone(processor.ops_queue_arc(QueueKind::Cpu)),
            shared: Some(Arc::clone(&shared)),
            filter: Arc::new(|_| true),
            completion: None,
            limit: BatchLimit::Tasks(1),
            notifier,
            kind: ResourceKind::Encoder,
            device: DeviceHandle::Cpu,
        },
        LanePool::new(LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu), Duration::from_secs(30)),
        Arc::new(AtomicUsize::new(0)),
        runner,
    ).unwrap();
    let pending = Arc::new(Mutex::new(None::<ClaimQueue<Meta, Chunk, (), ()>>));
    let (third_tx, third_rx) = mpsc::channel();
    let notifier = processor.start_workers(PoolConfig { min_workers: 2, max_workers: Some(2) }, || {
        let gpu_queue = Arc::clone(&shared);
        let gpu_pending = Arc::clone(&pending);
        let gpu_events = events.clone();
        let gpu_completion = Arc::clone(&completion);
        let gpu_feed = Feed(move || {
            let mut pending = gpu_pending.lock().unwrap();
            if pending.is_some() {
                return IterationOutcome::default();
            }
            let Some(mut claim) = gpu_queue.take() else {
                return IterationOutcome::default();
            };
            let id = claim.take_payload().unwrap().0;
            let (event, control) = Event::mock();
            let lane = Lane::new(LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu), None);
            let callback = gpu_completion.submit(lane, event, u64::from(id));
            *pending = Some(claim);
            gpu_events.send(Observation::GpuRun(id, thread::current().id(), control, callback)).unwrap();
            worked()
        });
        let gpu_pending = Arc::clone(&pending);
        let gpu_events = events.clone();
        let next = Arc::clone(&shared);
        let third_tx = third_tx.clone();
        let finish_gpu = move |finished: crate::f::finished_lane::FinishedLane| {
            let id = u32::try_from(finished.tag).unwrap();
            finished.result.unwrap();
            gpu_pending.lock().unwrap().take().unwrap().complete(Ok(()));
            gpu_events.send(Observation::Write(id, thread::current().id())).unwrap();
            if id == 1 {
                third_tx.send(next.push(meta(ExecutionEnvironment::Any, 3), Chunk(3))).unwrap();
            }
        };
        let cpu_queue = Arc::clone(&shared);
        let cpu = Arc::clone(&cpu);
        let cpu_events = events.clone();
        let cpu_feed = Feed(move || {
            let Some(claim) = cpu_queue.take() else {
                return IterationOutcome::default();
            };
            cpu_events.send(Observation::CpuClaim(claim.meta().1, thread::current().id())).unwrap();
            cpu.execute(claim, LeaseResource { handle: Arc::clone(&cpu), resource: None });
            worked()
        });
        WorkerLoop::new(Arc::clone(&completion), Box::new(finish_gpu), vec![Box::new(gpu_feed)],
            vec![Box::new(cpu_feed)], Box::new(Expand(|_: &[ResourceKind]| false)))
    }).unwrap();
    assert!(wake.set(notifier.clone()).is_ok());
    notifier.notify();
    let Observation::GpuRun(1, gpu_worker, control, callback) = receive(&rx) else { panic!("GPU did not pull first") };
    let Observation::CpuClaim(2, cpu_worker) = receive(&rx) else { panic!("CPU did not pull while GPU was busy") };
    assert!(matches!(receive(&rx), Observation::CpuRun(2, worker) if worker == cpu_worker));
    let ids = processor.pool.lock().unwrap().as_ref().unwrap().worker_ids.clone();
    assert!(ids.contains(&gpu_worker) && ids.contains(&cpu_worker));
    assert_eq!(first.state(), StateQueue::Running);
    assert_eq!(second.state(), StateQueue::Running);

    control.complete();
    callback.fire();
    assert!(matches!(receive(&rx), Observation::Write(1, worker) if worker != cpu_worker && ids.contains(&worker)));
    let Observation::GpuRun(3, worker, control, callback) = receive(&rx) else { panic!("next GPU batch did not start") };
    assert!(worker != cpu_worker && ids.contains(&worker));
    let third = receive(&third_rx);
    assert_eq!(second.state(), StateQueue::Running);
    control.complete();
    callback.fire();
    assert!(matches!(receive(&rx), Observation::Write(3, worker) if worker != cpu_worker && ids.contains(&worker)));
    resume.send(()).unwrap();
    assert!(matches!(receive(&rx), Observation::Write(2, worker) if worker == cpu_worker));
    processor.stop_workers();
    assert!(rx.try_recv().is_err());
    assert!(shared.is_empty());
    for ticket in [first, second, third] {
        assert_eq!(ticket.state(), StateQueue::Succeeded);
    }
}

#[test]
fn gpu_hints_prioritize_ready_expansion_without_excluding_a_compatible_device() {
    use ExecutionEnvironment::{Any, CpuOnly, GpuOnly};

    for hint in [None, Some(ResourceKind::Encoder), Some(ResourceKind::Scorer)] {
        let processor = Processor::<(), (), (), Meta, Chunk, (), (), NoPlanner>::new(NoPlanner);
        let shared = Arc::clone(processor.ops_queue_arc(QueueKind::Shared));
        let tickets = [CpuOnly, GpuOnly, Any, Any].into_iter().enumerate()
            .map(|(i, env)| { let id = i as u32 + 1; shared.push(meta(env, id), Chunk(id)) })
            .collect::<Vec<_>>();
        let expansion = Arc::new(AtomicBool::new(true));
        let (tx, rx) = mpsc::channel();
        let topology = NotificationTopology::new(1, Arc::new(|| {}));
        let completion = Arc::new(GpuCompletion::new(topology.notifier(0).unwrap()));
        processor.start_workers(PoolConfig { min_workers: 1, max_workers: Some(1) }, || {
            let mut pulls = 0;
            let queue = Arc::clone(&shared);
            let events = tx.clone();
            let gpu = Feed(move || {
                if pulls < 2 {
                    if let Some(mut claim) = queue.take_where(|m| m.0.environment() != CpuOnly) {
                        pulls += 1;
                        events.send(("gpu", claim.take_payload().unwrap().0)).unwrap();
                        claim.complete(Ok(()));
                        return worked();
                    }
                }
                IterationOutcome {
                    idle: hint.map(|kind| IdleNotice {
                        key: "gpu".into(), kind,
                        requirements: ResourceRequirements::new(kind, GpuOnly),
                    }).into_iter().collect(),
                    ..IterationOutcome::default()
                }
            });
            let queue = Arc::clone(&shared);
            let events = tx.clone();
            let cpu = Feed(move || {
                let Some(mut claim) = queue.take_where(|m| m.0.environment() != GpuOnly) else {
                    return IterationOutcome::default();
                };
                events.send(("cpu", claim.take_payload().unwrap().0)).unwrap();
                claim.complete(Ok(()));
                worked()
            });
            let ready = Arc::clone(&expansion);
            let events = tx.clone();
            let expand = Expand(move |hints: &[ResourceKind]| {
                assert_eq!(hints, hint.as_slice());
                if !ready.swap(false, Ordering::SeqCst) {
                    return false;
                }
                events.send(("expand", 0)).unwrap();
                true
            });
            WorkerLoop::new(Arc::clone(&completion), Box::new(|_| panic!("no GPU event")),
                vec![Box::new(gpu)], vec![Box::new(cpu)], Box::new(expand))
        }).unwrap();
        let observed: Vec<_> = (0..5).map(|_| receive(&rx)).collect();
        processor.stop_workers();
        let mut expected = vec![("gpu", 2), ("gpu", 3), ("cpu", 1), ("cpu", 4)];
        expected.insert(if hint.is_some() { 2 } else { 4 }, ("expand", 0));
        assert_eq!(observed, expected);
        assert!(rx.try_recv().is_err());
        assert!(tickets.iter().all(|t| t.state() == StateQueue::Succeeded));
    }
}

#[test]
fn dual_defaults_to_available_logical_cpus_minus_one() {
    let available = thread::available_parallelism().map_or(1, |n| n.get());
    assert_eq!(PoolConfig::for_dual().effective_workers(), available.saturating_sub(1).max(1));
}
