use crate::a::entry_id::EntryId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::flaky_index::FlakyIndex;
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
