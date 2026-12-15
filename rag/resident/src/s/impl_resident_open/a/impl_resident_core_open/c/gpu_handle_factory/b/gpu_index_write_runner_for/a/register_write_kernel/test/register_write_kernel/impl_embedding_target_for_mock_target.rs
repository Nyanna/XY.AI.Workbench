use crate::c::embedding_target::EmbeddingTarget;
use crate::a::entry_id::EntryId;
use crate::b::entry_metadata::EntryMetadata;
use crate::a::extensions::Extensions;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_target::MockTarget;
use crate::a::target_error::TargetError;
use std::convert::Into;
use std::iter::Iterator;
use std::ops::DerefMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;

impl EmbeddingTarget for MockTarget {
    fn write(
        &self,
        vectors: Vec<Vec<f32>>,
        metadata: Vec<EntryMetadata>,
        _extensions: &Extensions,
    ) -> Result<Vec<EntryId>, TargetError> {
        self.calls.fetch_add(1, SeqCst);
        if self.fail {
            return Err(TargetError("nope".into()));
        }
        assert_eq!(vectors.len(), metadata.len());
        *self.seen.lock().unwrap() = metadata;
        let mut ids: Vec<EntryId> = (0..vectors.len() as u64)
            .map(|i| EntryId(100 + i))
            .collect();
        if self.short {
            ids.pop();
        }
        Ok(ids)
    }
}
