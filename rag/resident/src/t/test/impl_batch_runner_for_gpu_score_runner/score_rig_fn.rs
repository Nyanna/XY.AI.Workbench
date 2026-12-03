use crate::a::d_type::DType;
use crate::a::slot_class::SlotClass;
use crate::b::index_spec::IndexSpec;
use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::t::device_class::DeviceClass;
use crate::t::encode_vector::encode_vector;
use crate::t::gpu_score_runner_for::gpu_score_runner_for;
use crate::t::gpu_workspace_for::gpu_workspace_for;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::score_rig::ScoreRig;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::unit_vector::unit_vector;
use crate::t::index_store::IndexStore;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::gpu_arena_subengine::gpu_arena_subengine;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::t::resident_fixtures::test_closer::test_closer;
use std::sync::Arc;
use crate::c::model_descriptor::ModelDescriptor;
use std::path::Path;
/// Index `docs` of `count` unit vectors stored as `dtype`, attached to GPU 0 with single-row
/// slots.
pub(crate) fn score_rig(tag: &str, count: usize, dtype: DType) -> ScoreRig {
    let (manager, sub) = gpu_arena_subengine(false);
    let dir = scratch_dir(tag);
    let descriptor = ModelDescriptor::e5_small_default(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small"),
        dtype,
    );
    let store = Arc::new(IndexStore::open(&dir, "docs", &descriptor).unwrap());
    let mut entries = Vec::new();
    for i in 0..count {
        let (id, meta) = chunk_meta_for(i as u32);
        let vector = unit_vector(i as u64, 384);
        store.upsert(id, &encode_vector(dtype, &vector).unwrap(), &meta).unwrap();
        entries.push((id, vector));
    }
    let index_manager = Arc::new(IndexManager::new(store.id.clone()));
    assert!(index_manager.attach(store.index()));
    let spec = IndexSpec {
        class: SlotClass::custom(1).unwrap(),
        dim: 384,
        dtype: store.index().dtype(),
        segment_bytes: 64 * 384 * dtype.size_in_bytes() as u64,
    };
    sub.attach_index(store.id.clone(), index_manager, spec).unwrap();
    let workspace = Arc::new(gpu_workspace_for(&sub).unwrap());
    let mut closer = test_closer();
    closer.device = DeviceClass::Gpu(0);
    let runner = gpu_score_runner_for(
            &sub,
            Arc::clone(&store),
            Arc::clone(&workspace),
            closer,
            384,
            Vec::new(),
        )
        .unwrap();
    ScoreRig {
        runner,
        workspace,
        store,
        sub,
        entries,
        _manager: manager,
        dir,
    }
}
