use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::counter_cuda::COUNTERCuda;
use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::loaded_weights::LoadedWeights;
use crate::d::tensor_ref::TensorRef;
use crate::j::vram_manager::VramManager;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real_subengine::real_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::write_weights_cuda::write_weightsCuda;
use std::mem::drop;
use std::sync::atomic::Ordering;
use crate::a::arena_kind::ArenaKind::Weights;
use std::env::temp_dir;
use std::fs::remove_file;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn weights_are_copied_into_vram_and_freed_with_the_set() {
    let n = COUNTERCuda.fetch_add(1, SeqCst);
    let path = temp_dir()
        .join(format!("cuda_backend_{}_{n}.safetensors", std::process::id()));
    write_weightsCuda(&path);
    let file = WeightFile::open(&path).unwrap();
    let (_backend, sub) = real_subengine();
    let set = sub.vram().stage_weights(&file, &|_| true).unwrap();
    assert_eq!(set.bytes(), 1024);
    assert_eq!(sub.vram().weights_used(), 1024);
    let region = sub.vram().arena_region(Weights).unwrap();
    for (name, expected) in [("a", 1.0f32), ("b", 2.0), ("c", 3.0)] {
        let tensor = set.tensors().get(name).unwrap();
        let mut first = [0u8; 4];
        region.read(tensor.offset_bytes(), &mut first).unwrap();
        assert_eq!(f32::from_le_bytes(first), expected, "{name}");
        assert_eq!(tensor.offset_bytes() % 256, 0);
    }
    drop(set);
    assert_eq!(sub.vram().weights_used(), 0);
    let _ = remove_file(path);
}
