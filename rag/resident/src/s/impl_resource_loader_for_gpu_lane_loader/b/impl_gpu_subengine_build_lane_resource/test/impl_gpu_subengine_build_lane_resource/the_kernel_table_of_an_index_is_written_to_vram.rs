use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type::DTypeD;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::f::gpu_error::GpuError;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
use crate::b::index_spec::IndexSpec;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::j::vram_manager::VramManager;
use crate::a::vram_table::VramTable;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_spec_cuda::index_specCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real_subengine::real_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::vector_cuda::vectorCuda;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::lane_kind::LaneKind::Update;

#[test]
fn the_kernel_table_of_an_index_is_written_to_vram() {
    let (_backend, sub) = real_subengine();
    sub.activate().unwrap();
    let id = IndexId::new("docs");
    let manager = Arc::new(IndexManager::new(id.clone()));
    let index = ReferenceIndex::new_shared(DTypeD::F32);
    assert!(manager.attach(Arc::clone(& index) as Arc < dyn Index >));
    let memory = sub.attach_index(id.clone(), manager, index_specCuda()).unwrap();
    for entry in 1..=3u64 {
        let bytes = vectorCuda(entry);
        index
            .write(
                EntryId(entry),
                PayloadRef {
                    vector: &bytes,
                    meta: b"m",
                },
            )
            .unwrap();
    }
    sub.ensure_entries(&id, &[EntryId(1), EntryId(2), EntryId(3)]).unwrap();
    let table = sub
        .core()
        .with_lane(Update, |lane| memory.gpu.sync_to_vram(lane))
        .unwrap()
        .unwrap();
    assert!(table.segment_count >= 1);
    assert_ne!(table.segments_addr, 0);
    let region = sub.vram().arena_region(ParameterBlock).unwrap();
    let mut head = vec![0u8; 32];
    region.read(0, &mut head).unwrap();
    assert!(head.iter().any(| b | * b != 0), "the table is empty");
}
