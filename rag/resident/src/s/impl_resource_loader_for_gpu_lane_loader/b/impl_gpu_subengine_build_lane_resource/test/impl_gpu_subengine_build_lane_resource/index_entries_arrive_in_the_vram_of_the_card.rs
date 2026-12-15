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
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use crate::f::subengine::Subengine;
use crate::j::vram_manager::VramManager;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_spec_cuda::index_specCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real_subengine::real_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::vector_cuda::vectorCuda;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::IndexSegments;

#[test]
fn index_entries_arrive_in_the_vram_of_the_card() {
    let (_backend, sub) = real_subengine();
    sub.activate().unwrap();
    let id = IndexId::new("docs");
    let manager = Arc::new(IndexManager::new(id.clone()));
    let index = ReferenceIndex::new_shared(DTypeD::F32);
    assert!(manager.attach(Arc::clone(& index) as Arc < dyn Index >));
    let memory = sub.attach_index(id.clone(), manager, index_specCuda()).unwrap();
    let ids: Vec<EntryId> = (1..=6).map(EntryId).collect();
    for entry in &ids {
        let bytes = vectorCuda(entry.0);
        index
            .write(
                *entry,
                PayloadRef {
                    vector: &bytes,
                    meta: b"m",
                },
            )
            .unwrap();
    }
    let report = sub.ensure_entries(&id, &ids).unwrap();
    assert_eq!(report.loaded, ids);
    assert!(report.failed.is_empty());
    assert!(report.bytes_moved > 0);
    let region = sub.vram().arena_region(IndexSegments).unwrap();
    let mut arena = vec![0u8; region.len()];
    region.read(0, &mut arena).unwrap();
    for entry in &ids {
        let bytes = vectorCuda(entry.0);
        assert!(
            arena.windows(bytes.len()).any(| w | w == bytes.as_slice()), "entry {}",
            entry.0
        );
    }
    assert!(memory.gpu.segment_count() >= 1);
}
