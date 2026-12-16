use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
use crate::b::index_spec::IndexSpec;
use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::resident_error::ResidentError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig::ScoreRig;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::stamp::Stamp;
use crate::n::step_closer::StepCloser;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_arena_subengine::gpu_arena_subengine;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_score_runner_for::gpu_score_runner_for::gpu_score_runner_for;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::b::gpu_workspace_for::gpu_workspace_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::unit_vector::unit_vector;
use crate::a::device_class::DeviceClass::Gpu;
use std::clone::Clone;
use std::path::Path;
use std::sync::Arc;
use std::vec::Vec;

/// Index `docs` of `count` unit vectors stored as `dtype`, attached to GPU 0 with single-row
/// slots.
pub(crate) fn score_rig(tag: &str, count: usize, dtype: DTypeD) -> ScoreRig {
    let (manager, sub) = gpu_arena_subengine(false);
    let dir = scratch_dirScratchDir(tag);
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
    closer.device = Gpu(0);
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
