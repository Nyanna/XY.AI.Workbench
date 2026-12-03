use crate::a::arena_kind::ArenaKind;
use crate::a::lock::lock;
use crate::a::task_id::TaskId;
use crate::d::index::Index;
use crate::d::ram_data::RamData;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::decode_vector::decode_vector;
use crate::t::device_class::DeviceClass;
use crate::t::encode_vector::encode_vector;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig_fn::index_rig;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::basis_vector::basis_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::task_output::task_output;
use std::fs;
use std::result::Result::Ok;

#[test]
fn device_rows_reach_vram_and_the_index_store() {
    let rig = index_rig("gpu-index-write");
    let (first, first_meta) = chunk_meta_for(0);
    let (second, second_meta) = chunk_meta_for(1);
    let mut rows = basis_vector(384, 0);
    rows.extend(basis_vector(384, 9).iter().map(|v| v * 0.5));
    let entries = [(first, first_meta.clone()), (second, second_meta.clone())];

    let (task, input) = rig.write_on_gpu(TaskId(7), &entries, &rows);

    assert_eq!(task_output(&task), Ok(RamData::HitList(vec![(first, 0.0), (second, 0.0)])));
    let index = rig.store.index();
    let gpu = &rig.runner.memory.gpu;
    let mut arena = vec![0u8; rig.sub.vram().arena_region(ArenaKind::IndexSegments).unwrap().len()];
    rig.sub.vram().arena_region(ArenaKind::IndexSegments).unwrap().read(0, &mut arena).unwrap();
    for ((id, meta), row) in entries.iter().zip(rows.chunks(384)) {
        let payload = index.read(*id);
        assert_eq!(decode_vector(index.dtype(), &payload.vector).unwrap(), row.to_vec());
        assert_eq!(ChunkMeta::decode(&payload.meta), Ok(meta.clone()));
        assert!(gpu.slot_of(*id).is_some(), "entry {} is bound to its VRAM slot", id.0);
        let resident = lock(gpu.inner.services.residency()).get(*id).unwrap();
        assert_eq!(Some(resident.stamp), index.stamp(*id));
        let bytes = encode_vector(index.dtype(), row).unwrap();
        assert!(arena.windows(bytes.len()).any(|w| w == bytes.as_slice()), "entry {} is in VRAM", id.0);
    }
    assert_eq!(
        rig.runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::IndexWrite, 1)]
    );
    assert!(rig.runner.pending.lock().unwrap().is_empty());
    assert_eq!(rig.plans.len(), 0);
    assert!(lock(&gpu.inner.state).in_flight.is_empty());
    let allocator = rig.workspace.allocators.allocator(ArenaKind::Workspace).unwrap();
    assert!(!allocator.bookkeeping.is_live(&input.handle), "the input region is released");
    let _ = fs::remove_dir_all(&rig.dir);
}
