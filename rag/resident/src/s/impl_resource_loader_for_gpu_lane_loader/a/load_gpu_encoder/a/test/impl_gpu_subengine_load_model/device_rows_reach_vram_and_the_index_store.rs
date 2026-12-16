use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::e::device_result::DeviceResult;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::a::entry_id::EntryId;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::d::index::Index;
use crate::o::index_memory::IndexMemory;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::g::index_store::IndexStore;
use crate::l::inner_state::InnerState;
use crate::a::meta_error::MetaError;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::payload_index::PayloadIndex;
use crate::i::pending_index_write::PendingIndexWrite;
use crate::d::ram_data::RamData;
use crate::b::region_handle::RegionHandle;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::resident_error::ResidentError;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::shared_bytes::SharedBytes;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::j::state_state::StateState;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::j::vram_manager::VramManager;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::basis_vector::basis_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::b::decode_vector::decode_vector;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig_fn::index_rigIndexRig;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::Workspace;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::fs::remove_dir_all;
use std::iter::Extend;
use std::iter::Iterator;
use std::ops::Mul;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn device_rows_reach_vram_and_the_index_store() {
    let rig = index_rigIndexRig("gpu-index-write");
    let (first, first_meta) = chunk_meta_for(0);
    let (second, second_meta) = chunk_meta_for(1);
    let mut rows = basis_vector(384, 0);
    rows.extend(basis_vector(384, 9).iter().map(|v| v * 0.5));
    let entries = [(first, first_meta.clone()), (second, second_meta.clone())];

    let (task, input) = rig.write_on_gpu(TaskId(7), &entries, &rows);

    assert_eq!(task_output(&task), Ok(RamData::HitList(vec![(first, 0.0), (second, 0.0)])));
    let index = rig.store.index();
    let gpu = &rig.runner.memory.gpu;
    let mut arena = vec![0u8; rig.sub.vram().arena_region(IndexSegments).unwrap().len()];
    rig.sub.vram().arena_region(IndexSegments).unwrap().read(0, &mut arena).unwrap();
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
    let allocator = rig.workspace.allocators.allocator(Workspace).unwrap();
    assert!(!allocator.bookkeeping.is_live(&input.handle), "the input region is released");
    let _ = remove_dir_all(&rig.dir);
}
