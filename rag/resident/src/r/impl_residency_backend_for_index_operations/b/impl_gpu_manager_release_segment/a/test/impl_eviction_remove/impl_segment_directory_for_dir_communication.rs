use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_communication::DirCommunication;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::segment_id::SegmentId;
use std::option::Option;

impl SegmentDirectory for DirCommunication {
    fn binding(&self, id: SegmentId) -> Option<SegmentBinding> {
        self.0.get(&id).cloned()
    }
}
