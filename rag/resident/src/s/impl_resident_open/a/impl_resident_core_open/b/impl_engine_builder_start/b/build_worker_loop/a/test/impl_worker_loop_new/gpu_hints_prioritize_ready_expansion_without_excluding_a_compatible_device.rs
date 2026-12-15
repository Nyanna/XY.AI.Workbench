use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::chunk_struct::Chunk;
use crate::c::claim_queue::ClaimQueue;
use crate::j::engine_work::EngineWork;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::expand_struct::Expand;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::feed::Feed;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::meta::Meta;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::no_planner::NoPlanner;
use crate::c::notification_topology::NotificationTopology;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::a::step_worker::StepWorker;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::c::ticket::Ticket;
use crate::b::work_source::WorkSource;
use crate::i::worker_loop::WorkerLoop;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::meta_fn::meta;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::receive::receive;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::worked::worked;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc;
use std::vec::Vec;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::execution_environment::ExecutionEnvironment::GpuOnly;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;
use std::sync::mpsc::channel;

#[test]
fn gpu_hints_prioritize_ready_expansion_without_excluding_a_compatible_device() {
    for hint in [None, Some(Encoder), Some(Scorer)] {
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
        let shared = processor.ops_queue_arc(Shared);
        let tickets = [
            CpuOnly,
            GpuOnly,
            Any,
            Any,
        ]
            .into_iter()
            .enumerate()
            .map(|(i, env)| {
                let id = i as u32 + 1;
                shared.push(meta(env, id), Chunk(id))
            })
            .collect::<Vec<_>>();
        let (tx, rx) = channel();
        let topology = NotificationTopology::new(1, Arc::new(|| {}));
        let completion = Arc::new(GpuCompletion::new(topology.notifier(0).unwrap()));
        let make_loop = || {
            let mut pulls = 0;
            let queue = Arc::clone(shared);
            let events = tx.clone();
            let gpu = Feed(move || {
                if pulls < 2 {
                    if let Some(mut claim) = queue
                        .take_where(|m| {
                            m.0.environment() != CpuOnly
                        })
                    {
                        pulls += 1;
                        events.send(("gpu", claim.take_payload().unwrap().0)).unwrap();
                        claim.complete(Ok(()));
                        return worked();
                    }
                }
                IterationOutcome {
                    idle: hint
                        .map(|kind| IdleNotice {
                            key: "gpu".into(),
                            kind,
                            requirements: ResourceRequirements::new(
                                kind,
                                GpuOnly,
                            ),
                        })
                        .into_iter()
                        .collect(),
                    ..IterationOutcome::default()
                }
            });
            let queue = Arc::clone(shared);
            let events = tx.clone();
            let cpu = Feed(move || {
                let Some(mut claim) = queue
                    .take_where(|m| m.0.environment() != GpuOnly)
                else {
                    return IterationOutcome::default();
                };
                events.send(("cpu", claim.take_payload().unwrap().0)).unwrap();
                claim.complete(Ok(()));
                worked()
            });
            let mut ready = true;
            let events = tx.clone();
            let expand = Expand(move |hints: &[ResourceKind]| {
                assert_eq!(hints, hint.as_slice());
                if !ready {
                    return false;
                }
                ready = false;
                events.send(("expand", 0)).unwrap();
                true
            });
            WorkerLoop::new(
                Arc::clone(&completion),
                Box::new(|_| panic!("no GPU event")),
                vec![Box::new(gpu)],
                vec![Box::new(cpu)],
                Box::new(expand),
            )
        };
        let work = EngineWork {
            loops: vec![Mutex::new(make_loop()), Mutex::new(make_loop())],
            gpu_idle: Some(Mutex::new(Vec::new())),
        };
        assert_eq!(work.run_once(0), StepWorker::Worked);
        assert_eq!(work.run_once(0), StepWorker::Worked);
        assert_eq!(work.run_once(0), StepWorker::Idle);
        for _ in 0..3 {
            assert_eq!(work.run_once(1), StepWorker::Worked);
        }
        assert_eq!(work.run_once(1), StepWorker::Idle);
        let observed: Vec<_> = (0..5).map(|_| receive(&rx)).collect();
        let mut expected = vec![("gpu", 2), ("gpu", 3), ("cpu", 1), ("cpu", 4)];
        expected.insert(if hint.is_some() { 2 } else { 4 }, ("expand", 0));
        assert_eq!(observed, expected);
        assert!(rx.try_recv().is_err());
        assert!(tickets.iter().all(| t | t.state() == StateQueue::Succeeded));
    }
}
