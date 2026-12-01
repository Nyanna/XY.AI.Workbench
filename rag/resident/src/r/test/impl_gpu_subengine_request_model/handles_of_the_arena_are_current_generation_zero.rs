use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::rig_index::RigIndex;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::rig_index_fn::rigIndex;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::segment_handle::segment_handle;

#[test]
fn handles_of_the_arena_are_current_generation_zero() {
    let rig = rigIndex();
    let handle = segment_handle(&rig);
    assert_eq!(handle.generation(), Generation::INITIAL);
}
