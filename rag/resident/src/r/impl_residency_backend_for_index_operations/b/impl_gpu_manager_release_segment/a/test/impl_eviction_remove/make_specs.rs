use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_communication::DirCommunication;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::seg1_base::SEG1_BASE;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::seg2_base::SEG2_BASE;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fixed_communication::fixedCommunication;
use std::vec::Vec;

pub(crate) fn make_specs(dir: &mut DirCommunication) -> Vec<SegmentSpec> {
    vec![fixedCommunication(dir, 1, 1, SEG1_BASE, 4), fixedCommunication(dir, 2, 2, SEG2_BASE, 2),]
}
