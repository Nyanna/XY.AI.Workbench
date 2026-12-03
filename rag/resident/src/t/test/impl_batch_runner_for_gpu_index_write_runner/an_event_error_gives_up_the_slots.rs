use crate::a::arena_kind::ArenaKind;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::launch::Launch;
use crate::a::lock::lock;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::b::event_error::EventError;
use crate::d::index::Index;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig_fn::index_rig;
use crate::t::resident_fixtures::basis_vector::basis_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_task_error::ResidentTaskError;
use std::fs;
use std::result::Result::Err;
#[test]
fn an_event_error_gives_up_the_slots() {
    let rig = index_rig("gpu-index-event-error");
    let (id, meta) = chunk_meta_for(6);
    let input = rig.device_rows(&basis_vector(384, 1));
    let (step, task) = rig
        .write_step(
            TaskId(5),
            &[(id, meta)],
            ChainInput::Data(StepOutput::Device(input.clone())),
        );
    let (_backend, mut lane) = gpu_lane();
    let mut batch = exec_batch(vec![step], None);
    let launched = rig.runner.run(&mut lane, &mut batch);
    assert_eq!(launched, Launch::Pending, "{:?}", task.result());
    lane.record_event().unwrap().wait().unwrap();
    let failure = EventError {
        device: DeviceHandle::Gpu(0),
        cause: "device lost".into(),
    };
    rig.runner.collect(&mut lane, batch, Err(failure));
    assert_eq!(
        task_output(& task), Err(ResidentTaskError::Op { kind :
        OperationKind::IndexWrite, device : DeviceKind::Gpu, reason : "device lost"
        .into(), })
    );
    assert_eq!(rig.store.index().stamp(id), None);
    let gpu = &rig.runner.memory.gpu;
    assert_eq!(gpu.slot_of(id), None);
    assert!(lock(& gpu.inner.state).in_flight.is_empty());
    assert!(rig.runner.pending.lock().unwrap().is_empty());
    let allocator = rig.workspace.allocators.allocator(ArenaKind::Workspace).unwrap();
    assert!(! allocator.bookkeeping.is_live(& input.handle));
    assert!(rig.runner.closer.counters.snapshot().ops.is_empty());
    let _ = fs::remove_dir_all(&rig.dir);
}
