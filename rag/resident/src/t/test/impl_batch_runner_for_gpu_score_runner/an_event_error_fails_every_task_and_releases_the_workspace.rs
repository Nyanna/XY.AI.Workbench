use crate::a::arena_kind::ArenaKind;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::launch::Launch;
use crate::a::lock::lock;
use crate::a::operation_kind::OperationKind;
use crate::a::scoring::Scoring;
use crate::b::event_error::EventError;
use crate::f::batch_runner::BatchRunner;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::score_rig_fn::score_rig;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::similarity_step_of::similarity_step_of;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_task_error::ResidentTaskError;
use crate::a::d_type::DType;
use std::fs;
use std::result::Result::Err;
#[test]
fn an_event_error_fails_every_task_and_releases_the_workspace() {
    let rig = score_rig("gpu-score-event-error", 10, DType::F16);
    let query = rig.entries[0].1.clone();
    let (first, first_task) = similarity_step_of(Scoring::Cosine, &query, 1);
    let (second, second_task) = similarity_step_of(Scoring::DotProduct, &query, 2);
    let (_backend, mut lane) = gpu_lane();
    let mut batch = exec_batch(vec![first, second], None);
    let launched = rig.runner.run(&mut lane, &mut batch);
    assert_eq!(launched, Launch::Pending, "{:?}", first_task.result());
    let regions: Vec<_> = lock(&rig.runner.pending)
        .values()
        .map(|pending| pending.region)
        .collect();
    assert_eq!(regions.len(), 2);
    lane.record_event().unwrap().wait().unwrap();
    let failure = EventError {
        device: DeviceHandle::Gpu(0),
        cause: "device lost".into(),
    };
    rig.runner.collect(&mut lane, batch, Err(failure));
    for task in [&first_task, &second_task] {
        assert_eq!(
            task_output(task), Err(ResidentTaskError::Op { kind :
            OperationKind::Similarity, device : DeviceKind::Gpu, reason : "device lost"
            .into(), })
        );
    }
    let allocator = rig.workspace.allocators.allocator(ArenaKind::Workspace).unwrap();
    for region in &regions {
        assert!(! allocator.bookkeeping.is_live(region), "the region is released");
    }
    assert!(rig.runner.closer.counters.snapshot().ops.is_empty());
    assert!(lock(& rig.runner.pending).is_empty());
    assert_eq!(* lock(& rig.runner.in_flight), 0);
    let _ = fs::remove_dir_all(&rig.dir);
}
