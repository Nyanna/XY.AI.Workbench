use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::matches_the_cpu_reference::matches_the_cpu_reference;

#[test]
fn a_copy_of_an_entry_ranks_first_in_an_f16_mirror() {
    matches_the_cpu_reference(DType::F16, "gpu-score-f16");
}
