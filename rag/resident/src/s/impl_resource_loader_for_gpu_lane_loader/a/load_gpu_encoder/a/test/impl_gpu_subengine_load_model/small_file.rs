use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_dir_vram::TestDirVram;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_weights_vram::write_weightsVram;

/// `a`: 400 bytes at 0, `b`: 40 bytes at 512, `c`: 256 bytes at 768; 1024 bytes in all.
pub(crate) fn small_file(dir: &TestDirVram) -> WeightFile {
    let path = dir.0.join("small.safetensors");
    write_weightsVram(&path, &[("a", 100), ("b", 10), ("c", 64)]);
    WeightFile::open(&path).unwrap()
}
