#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::dir_communication::DirCommunication;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::segment_id::SegmentId;
use std::option::Option;

impl SegmentDirectory for DirCommunication {
    fn binding(&self, id: SegmentId) -> Option<SegmentBinding> {
        self.0.get(&id).cloned()
    }
}
