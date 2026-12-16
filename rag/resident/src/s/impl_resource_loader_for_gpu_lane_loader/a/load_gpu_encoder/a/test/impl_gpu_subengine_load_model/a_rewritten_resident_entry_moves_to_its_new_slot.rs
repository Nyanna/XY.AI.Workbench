use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::e::device_result::DeviceResult;
use crate::a::entry_id::EntryId;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::d::index::Index;
use crate::o::index_memory::IndexMemory;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::g::index_store::IndexStore;
use crate::l::inner_state::InnerState;
use crate::a::meta_error::MetaError;
use crate::b::payload_index::PayloadIndex;
use crate::d::ram_data::RamData;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::resident_error::ResidentError;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::shared_bytes::SharedBytes;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::j::state_state::StateState;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::basis_vector::basis_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::b::decode_vector::decode_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig_fn::index_rigIndexRig;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use std::clone::Clone;
use std::fs::remove_dir_all;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn a_rewritten_resident_entry_moves_to_its_new_slot() {
    let rig = index_rigIndexRig("gpu-index-rewrite");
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
    let _ = remove_dir_all(&rig.dir);
}
