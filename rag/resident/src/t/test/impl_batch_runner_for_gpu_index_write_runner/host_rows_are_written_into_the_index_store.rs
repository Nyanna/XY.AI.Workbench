use crate::a::launch::Launch;
use crate::a::task_id::TaskId;
use crate::d::index::Index;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::decode_vector::decode_vector;
use crate::t::device_class::DeviceClass;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig_fn::index_rig;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::basis_vector::basis_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::task_output::task_output;
use std::fs;
use std::result::Result::Ok;

#[test]
fn host_rows_are_written_into_the_index_store() {
    let rig = index_rig("gpu-index-host");
    let (id, meta) = chunk_meta_for(4);
    let row = basis_vector(384, 5);
    let input = ChainInput::Data(StepOutput::Ram(RamData::Floats(row.clone())));
    let (step, task) = rig.write_step(TaskId(3), &[(id, meta.clone())], input);
    let (_backend, mut lane) = gpu_lane();

    assert_eq!(rig.runner.run(&mut lane, &mut exec_batch(vec![step], None)), Launch::Finished);

    assert_eq!(task_output(&task), Ok(RamData::HitList(vec![(id, 0.0)])));
    let index = rig.store.index();
    let payload = index.read(id);
    assert_eq!(decode_vector(index.dtype(), &payload.vector).unwrap(), row);
    assert_eq!(ChunkMeta::decode(&payload.meta), Ok(meta));
    assert_eq!(rig.runner.memory.gpu.slot_of(id), None, "the mirror loads host rows on demand");
    assert_eq!(
        rig.runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::IndexWrite, 1)]
    );
    let _ = fs::remove_dir_all(&rig.dir);
}
