use crate::a::batch_key::BatchKey;
use crate::b::batch_payload::BatchPayload;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::score_job::ScoreJob;
use std::clone::Clone;
use std::option::Option;
use std::vec::Vec;

impl BatchPayload for ScoreJob {
    fn batch_key(&self) -> Option<BatchKey> {
        self.key.clone()
    }

    fn sequences(&self) -> &[Vec<u32>] {
        &[]
    }
}
