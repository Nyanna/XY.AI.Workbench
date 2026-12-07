use crate::a::abort_step::AbortStep;
use crate::a::arena_kind::ArenaKind;
use crate::a::launch::Launch;
use crate::a::lock::lock;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
use crate::a::task_state::TaskState;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig_fn::index_rig;
use crate::t::resident_fixtures::basis_vector::basis_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use std::fs;

#[test]
fn discard_releases_slots_and_input_without_publishing() {
    let rig = index_rig("gpu-index-discard");
    let (id, meta) = chunk_meta_for(6);
    let input = rig.device_rows(&basis_vector(384, 1));
    let (step, task) = rig.write_step(TaskId(5), &[(id, meta)],
        ChainInput::Data(StepOutput::Device(input.clone())));
    let context = step.step.context().clone();
    let (_backend, mut lane) = gpu_lane();
    let mut batch = exec_batch(vec![step], None);
    assert_eq!(rig.runner.run(&mut lane, &mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    rig.runner.discard(&batch);
    for mut step in batch.tasks { step.abort_step(); }
    rig.plans.sweep();
    assert_eq!(task.state(), TaskState::Cancelled);
    assert!(matches!(task.result(), Some(Err(TaskError::Cancelled))));
    assert!(context.first_error().is_none());
    assert_eq!(context.open_operations(), 0);
    assert_eq!(rig.store.index().stamp(id), None);
    assert_eq!(rig.runner.memory.gpu.slot_of(id), None);
    assert!(lock(&rig.runner.memory.gpu.inner.state).in_flight.is_empty());
    assert!(lock(&rig.runner.pending).is_empty());
    assert!(lock(&rig.plans.plans).is_empty());
    let allocator = rig.workspace.allocators.allocator(ArenaKind::Workspace).unwrap();
    assert!(!allocator.bookkeeping.is_live(&input.handle));
    assert!(rig.runner.closer.counters.snapshot().ops.is_empty());
    let _ = fs::remove_dir_all(&rig.dir);
}
