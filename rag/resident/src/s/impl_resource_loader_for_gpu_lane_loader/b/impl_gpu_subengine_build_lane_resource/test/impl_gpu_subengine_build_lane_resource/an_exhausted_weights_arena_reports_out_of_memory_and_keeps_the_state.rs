use crate::b::allocator_error::AllocatorError;
use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::all_vram::allVram;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_vram::managerVram;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::offsets::offsets;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::small_file::small_file;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::write_weights_vram::write_weightsVram;
use std::ops::Index;

#[test]
fn an_exhausted_weights_arena_reports_out_of_memory_and_keeps_the_state() {
    let dir = TestDirVram::new();
    let big = dir.0.join("big.safetensors");
    write_weightsVram(&big, &[("huge", (MIBFixture as usize) / 4 + 1)]);
    let big = WeightFile::open(&big).unwrap();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    let kept = vram.stage_weights(&file, &allVram).unwrap();
    let err = vram.stage_weights(&big, &allVram).err().unwrap();
    assert!(
        matches!(err, GpuError::Memory(AllocatorError::OutOfMemory { .. })), "{err:?}"
    );
    assert_eq!(vram.weights_used(), 1024);
    assert_eq!(offsets(& kept) [0].1, 0);
    let more = vram.stage_weights(&file, &allVram).unwrap();
    assert_eq!(offsets(& more) [0].1, 1024);
}
