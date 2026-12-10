use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::all_vram::allVram;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_vram::managerVram;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::offsets::offsets;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::small_file::small_file;
use std::string::ToString;

#[test]
fn weights_are_copied_to_aligned_offsets() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    assert_eq!(vram.weights_used(), 0);
    assert_eq!(vram.weights_capacity(), MIBFixture);
    let set = vram.stage_weights(&file, &allVram).unwrap();
    assert!(vram.arenas_ready());
    assert_eq!(set.bytes(), 1024);
    assert_eq!(vram.weights_used(), 1024);
    assert_eq!(
        offsets(& set), vec![("a".to_string(), 0), ("b".to_string(), 512), ("c"
        .to_string(), 768)]
    );
    let region = vram.arena_region(ArenaKind::Weights).unwrap();
    let mut b = [0u8; 4];
    region.read(512, &mut b).unwrap();
    assert_eq!(f32::from_le_bytes(b), 2.0);
    region.read(768, &mut b).unwrap();
    assert_eq!(f32::from_le_bytes(b), 3.0);
    region.read(396, &mut b).unwrap();
    assert_eq!(f32::from_le_bytes(b), 1.0);
}
