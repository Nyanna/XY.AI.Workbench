#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::i::manifest::Manifest;

pub(crate) struct Moved {
    pub(crate) dir: DirHit,
    pub(crate) older: Manifest,
    pub(crate) newer: Manifest,
    pub(crate) only_new: Manifest,
}
