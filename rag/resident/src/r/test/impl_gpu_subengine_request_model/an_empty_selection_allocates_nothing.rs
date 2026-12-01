use crate::f::gpu_error::GpuError;
use crate::e::loaded_weights::LoadedWeights;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::d::tensor_ref::TensorRef;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::manager_vram::managerVram;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::small_file::small_file;
use std::mem::drop;

#[test]
fn an_empty_selection_allocates_nothing() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    let set = vram.stage_weights(&file, &|_| false).unwrap();
    assert_eq!(set.bytes(), 0);
    assert!(set.tensors().tensors.is_empty());
    assert_eq!(vram.weights_used(), 0);
    drop(set);
    assert_eq!(vram.weights_used(), 0);
}
