use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::held::Held;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::note::note;
use std::ops::Drop;

impl Drop for Held {
    fn drop(&mut self) {
        note(&self.0, "unlock_structure");
    }
}
