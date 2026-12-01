use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
use std::clone::Clone;
use std::option::Option;

impl BatchMeta for TestMetaLane {
    fn batch_key(&self) -> Option<BatchKey> {
        self.key.clone()
    }

    fn seq_lengths(&self) -> &[usize] {
        &self.lens
    }
}
