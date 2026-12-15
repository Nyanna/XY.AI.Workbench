use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_meta::JobMeta;
use std::clone::Clone;
use std::option::Option;

impl BatchMeta for JobMeta {
    fn batch_key(&self) -> Option<BatchKey> {
        self.key.clone()
    }

    fn seq_lengths(&self) -> &[usize] {
        &[]
    }
}
