use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::i::manifest::Manifest;

pub(crate) struct Moved {
    pub(crate) dir: DirHit,
    pub(crate) older: Manifest,
    pub(crate) newer: Manifest,
    pub(crate) only_new: Manifest,
}
