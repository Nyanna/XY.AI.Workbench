#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::dir_communication::DirCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg1_base::SEG1_BASE;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg2_base::SEG2_BASE;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::fixed_communication::fixedCommunication;
use std::vec::Vec;

pub(crate) fn make_specs(dir: &mut DirCommunication) -> Vec<SegmentSpec> {
    vec![fixedCommunication(dir, 1, 1, SEG1_BASE, 4), fixedCommunication(dir, 2, 2, SEG2_BASE, 2),]
}
