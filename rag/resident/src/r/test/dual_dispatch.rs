use crate::a::batch_key::BatchKey;
use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::expand_step::ExpandStep;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::a::resource_kind::ResourceKind;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::b::event_error::EventError;
use crate::b::lane_config::LaneConfig;
use crate::c::claim_queue::ClaimQueue;
use crate::c::mock_event_control::MockEventControl;
use crate::c::notification_topology::NotificationTopology;
use crate::d::background_pool::BackgroundPool;
use crate::d::event::Event;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::d::lease_resource::LeaseResource;
use crate::d::queue::Queue;
use crate::e::lane::Lane;
use crate::e::resource_exec::ResourceExec;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::batch_runner::BatchRunner;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::gpu_completion::GpuCompletion;
use crate::g::iteration_outcome::IterationOutcome;
use crate::g::lane_pool::LanePool;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::h::feed_step::FeedStep;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::i::worker_loop::WorkerLoop;
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_launch::a::impl_lane_resource_park::a::completion_callback::CompletionCallback;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use crate::b::exec_batch::ExecBatch;
struct Meta(ResourceRequirements);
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
    started: mpsc::Sender<u32>,
    resume: Mutex<mpsc::Receiver<()>>,
    written: Arc<Mutex<Vec<(&'static str, u32)>>>,
}
impl BatchRunner<Chunk> for CpuRunner {
    fn run(&self, _: &mut Lane, batch: &mut ExecBatch<Chunk>) -> Launch {
        let id = batch.tasks[0].0;
        self.started.send(id).unwrap();
        self.resume.lock().unwrap().recv_timeout(Duration::from_secs(10)).unwrap();
        self.written.lock().unwrap().push(("cpu", id));
        Launch::Finished
    }
    fn collect(&self, _: &mut Lane, _: ExecBatch<Chunk>, _: Result<(), EventError>) {}
}
struct Feed<F>(F);
impl<F: FnMut() -> bool + Send> FeedStep for Feed<F> {
    fn feed(&mut self, _: Instant) -> IterationOutcome {
        IterationOutcome {
            claimed: usize::from((self.0)()),
            ..IterationOutcome::default()
        }
    }
}
struct Expand<F>(F);
impl<F: FnMut() -> bool + Send> ExpandStep for Expand<F> {
    fn expand_next(&mut self) -> bool {
        (self.0)()
    }
}
struct PendingGpu {
    entry: ClaimQueue<Meta, Chunk, (), ()>,
    id: u32,
    control: MockEventControl,
    callback: Option<CompletionCallback>,
}
#[test]
fn dual_claims_shared_work_and_reuses_gpu_while_cpu_is_blocked() {
    let topology = NotificationTopology::new(1, Arc::new(|| {}));
    let notifier = topology.notifier(0).unwrap();
    let completion = Arc::new(GpuCompletion::new(notifier.clone()));
    let shared = Arc::new(Queue::<Meta, Chunk, (), ()>::new());
    let meta = || Meta(
        ResourceRequirements::new(ResourceKind::Encoder, ExecutionEnvironment::Any),
    );
    let first = shared.push(meta(), Chunk(1));
    let second = shared.push(meta(), Chunk(2));
    let written = Arc::new(Mutex::new(Vec::new()));
    let pending_gpu: Arc<Mutex<Option<PendingGpu>>> = Arc::new(Mutex::new(None));
    let gpu_for_feed = Arc::clone(&pending_gpu);
    let gpu_queue = Arc::clone(&shared);
    let gc = Arc::clone(&completion);
    let gpu_feed = Feed(move || {
        let mut pending = gpu_for_feed.lock().unwrap();
        if pending.is_some() {
            return false;
        }
        let Some(mut entry) = gpu_queue.take() else {
            return false;
        };
        let id = entry.take_payload().unwrap().0;
        let (event, control) = Event::mock();
        let lane = Lane::new(
            LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu),
            None,
        );
        let callback = gc.submit(lane, event, u64::from(id));
        *pending = Some(PendingGpu {
            entry,
            id,
            control,
            callback: Some(callback),
        });
        true
    });
    let gpu_for_result = Arc::clone(&pending_gpu);
    let gpu_written = Arc::clone(&written);
    let finish_gpu = move |finished: crate::f::finished_lane::FinishedLane| {
        let pending = gpu_for_result.lock().unwrap().take().unwrap();
        assert_eq!(finished.tag, u64::from(pending.id));
        finished.result.unwrap();
        gpu_written.lock().unwrap().push(("gpu", pending.id));
        pending.entry.complete(Ok(()));
    };
    let pool = Arc::new(BackgroundPool::new("test-cpu-encoder", 1).unwrap());
    let (started, started_rx) = mpsc::channel();
    let (resume, resume_rx) = mpsc::channel();
    let runner = Arc::new(CpuRunner {
        started,
        resume: Mutex::new(resume_rx),
        written: Arc::clone(&written),
    });
    let mut cpu = CpuLaneResource::new(
            LaneResourceConfig {
                own: Arc::new(Queue::new()),
                shared: Some(Arc::clone(&shared)),
                filter: Arc::new(|_| true),
                completion: None,
                limit: BatchLimit::Tasks(1),
                notifier,
                kind: ResourceKind::Encoder,
                device: DeviceHandle::Cpu,
            },
            LanePool::new(
                LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu),
                Duration::from_secs(30),
            ),
            Arc::new(AtomicUsize::new(0)),
            runner,
        )
        .unwrap();
    Arc::get_mut(&mut cpu).unwrap().executor = Some(Arc::downgrade(&pool));
    let cpu_queue = Arc::clone(&shared);
    let cpu_feed = Feed(move || {
        if !cpu.has_capacity() {
            return false;
        }
        let Some(claim) = cpu_queue.take() else {
            return false;
        };
        cpu.execute(
            claim,
            LeaseResource {
                handle: Arc::clone(&cpu),
                resource: None,
            },
        );
        true
    });
    let expand_ready = Arc::new(AtomicBool::new(false));
    let expand_ready_worker = Arc::clone(&expand_ready);
    let third = Arc::new(Mutex::new(None));
    let third_worker = Arc::clone(&third);
    let expand = Expand(move || {
        if !expand_ready_worker.swap(false, Ordering::SeqCst) {
            return false;
        }
        *third_worker.lock().unwrap() = Some(shared.push(meta(), Chunk(3)));
        true
    });
    let mut worker = WorkerLoop::new(
        completion,
        Box::new(finish_gpu),
        vec![Box::new(gpu_feed)],
        vec![Box::new(cpu_feed)],
        Box::new(expand),
    );
    worker.dispatch_gate = Some(Arc::new(Mutex::new(())));
    assert!(worker.dispatch(Instant::now()));
    assert_eq!(pending_gpu.lock().unwrap().as_ref().unwrap().id, 1);
    assert_eq!(started_rx.recv_timeout(Duration::from_secs(5)).unwrap(), 2);
    assert_eq!(first.state(), StateQueue::Running);
    assert_eq!(second.state(), StateQueue::Running);
    assert!(written.lock().unwrap().is_empty());
    expand_ready.store(true, Ordering::SeqCst);
    assert!(worker.dispatch(Instant::now()));
    let third = third.lock().unwrap().take().unwrap();
    assert_eq!(third.state(), StateQueue::Pending);
    let complete_gpu = || {
        let mut pending = pending_gpu.lock().unwrap();
        let pending = pending.as_mut().unwrap();
        pending.control.complete();
        pending.callback.take().unwrap().fire();
    };
    complete_gpu();
    assert!(worker.dispatch(Instant::now()));
    assert_eq!(first.state(), StateQueue::Succeeded);
    assert_eq!(pending_gpu.lock().unwrap().as_ref().unwrap().id, 3);
    assert_eq!(third.state(), StateQueue::Running);
    assert_eq!(second.state(), StateQueue::Running);
    complete_gpu();
    assert!(worker.dispatch(Instant::now()));
    assert_eq!(third.state(), StateQueue::Succeeded);
    assert_eq!(second.state(), StateQueue::Running);
    resume.send(()).unwrap();
    pool.shutdown();
    assert_eq!(second.state(), StateQueue::Succeeded);
    assert!(! worker.dispatch(Instant::now()));
    assert_eq!(* written.lock().unwrap(), [("gpu", 1), ("gpu", 3), ("cpu", 2)]);
}
