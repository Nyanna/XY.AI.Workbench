use crate::a::d_type_d::DTypeD;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::b::index_spec::IndexSpec;
use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::n::step_closer::StepCloser;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_arena_subengine::gpu_arena_subengine;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::b::gpu_index_write_runner_for::gpu_index_write_runner_for::gpu_index_write_runner_for;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::b::gpu_workspace_for::gpu_workspace_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::test_closer::test_closer;
use crate::a::device_class::DeviceClass::Gpu;
use std::clone::Clone;
use std::sync::Arc;
/// Index `docs` of the e5 descriptor, attached to GPU 0 with single-row slots.
pub(crate) fn index_rigIndexRig(tag: &str) -> IndexRigIndexRig {
    let (manager, sub) = gpu_arena_subengine(false);
    let dir = scratch_dirScratchDir(tag);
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
    closer.device = Gpu(0);
    let runner = gpu_index_write_runner_for(
            &sub,
            store.clone(),
            Arc::clone(&workspace),
            plans.clone(),
            closer,
            384,
        )
        .unwrap();
    IndexRigIndexRig {
        runner,
        workspace,
        plans,
        store,
        sub,
        _manager: manager,
        dir,
    }
}
