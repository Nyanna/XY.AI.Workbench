use crate::a::lock::lock;
use crate::a::task_id::TaskId;
use crate::d::index::Index;
use crate::d::ram_data::RamData;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::decode_vector::decode_vector;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig_fn::index_rig;
use crate::t::resident_fixtures::basis_vector::basis_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::task_output::task_output;
use std::fs;
use std::result::Result::Ok;

#[test]
fn a_rewritten_resident_entry_moves_to_its_new_slot() {
    let rig = index_rig("gpu-index-rewrite");
    let (id, meta) = chunk_meta_for(2);
    let entries = [(id, meta.clone())];
    let gpu = &rig.runner.memory.gpu;

    let (task, _) = rig.write_on_gpu(TaskId(1), &entries, &basis_vector(384, 3));
    assert_eq!(task_output(&task), Ok(RamData::HitList(vec![(id, 0.0)])));
    let old = gpu.slot_of(id).expect("the first write binds a slot");

    let second = basis_vector(384, 11);
    let (task, _) = rig.write_on_gpu(TaskId(2), &entries, &second);
    assert_eq!(task_output(&task), Ok(RamData::HitList(vec![(id, 0.0)])));

    let index = rig.store.index();
    let new = gpu.slot_of(id).expect("the second write binds a slot");
    assert_ne!(new, old);
    let payload = index.read(id);
    assert_eq!(decode_vector(index.dtype(), &payload.vector).unwrap(), second);
    assert_eq!(ChunkMeta::decode(&payload.meta), Ok(meta));
    let resident = lock(gpu.inner.services.residency()).get(id).unwrap();
    assert_eq!(Some(resident.stamp), index.stamp(id));
    assert!(lock(&gpu.inner.state).retired_slots.contains(&(old, id)), "the old slot is retired");
    let _ = fs::remove_dir_all(&rig.dir);
}
