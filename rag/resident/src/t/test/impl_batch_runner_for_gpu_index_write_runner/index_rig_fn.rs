use crate::a::slot_class::SlotClass;
use crate::b::index_spec::IndexSpec;
use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::t::device_class::DeviceClass;
use crate::t::gpu_index_write_runner_for::gpu_index_write_runner_for;
use crate::t::gpu_workspace_for::gpu_workspace_for;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig::IndexRig;
use crate::t::index_store::IndexStore;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::gpu_arena_subengine::gpu_arena_subengine;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;

/// Index `docs` of the e5 descriptor, attached to GPU 0 with single-row slots.
pub(crate) fn index_rig(tag: &str) -> IndexRig {
    let (manager, sub) = gpu_arena_subengine(false);
    let dir = scratch_dir(tag);
    let store = Arc::new(IndexStore::open(&dir, "docs", &e5_descriptor()).unwrap());
    let index_manager = Arc::new(IndexManager::new(store.id.clone()));
    assert!(index_manager.attach(store.index()));
    let dtype = store.index().dtype();
    let spec = IndexSpec {
        class: SlotClass::custom(1).unwrap(),
        dim: 384,
        dtype,
        segment_bytes: 64 * 384 * dtype.size_in_bytes() as u64,
    };
    sub.attach_index(store.id.clone(), index_manager, spec).unwrap();
    let workspace = Arc::new(gpu_workspace_for(&sub).unwrap());
    let plans = WritePlanRegistry::new();
    let mut closer = test_closer();
    closer.device = DeviceClass::Gpu(0);
    let runner = gpu_index_write_runner_for(
        &sub,
        Arc::clone(&store),
        Arc::clone(&workspace),
        plans.clone(),
        closer,
        384,
    )
    .unwrap();
    IndexRig { runner, workspace, plans, store, sub, _manager: manager, dir }
}
