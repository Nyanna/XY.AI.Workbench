use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::rig_index::RigIndex;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::rig_index_fn::rigIndex;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::segment_handle::segment_handle;

#[test]
fn handles_of_the_arena_are_current_generation_zero() {
    let rig = rigIndex();
    let handle = segment_handle(&rig);
    assert_eq!(handle.generation(), Generation::INITIAL);
}
