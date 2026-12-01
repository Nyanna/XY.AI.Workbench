use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;

impl EnvCommunication {
    pub(crate) fn seed(&self, entry_id: u64, meta: &[u8]) {
        let payload = PayloadRef {
            vector: &[0u8; 4],
            meta,
        };
        self.index.inner.write(EntryId(entry_id), payload).unwrap();
    }
}
