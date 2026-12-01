use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::vector_fixture::vectorFixture;

impl RigIndexOps {
    pub(crate) fn put(&self, ids: std::ops::RangeInclusive<u64>) {
        for id in ids {
            self.index
                .write(
                    EntryId(id),
                    PayloadRef {
                        vector: &vectorFixture(2, id as f32),
                        meta: b"meta",
                    },
                )
                .unwrap();
        }
    }
}
