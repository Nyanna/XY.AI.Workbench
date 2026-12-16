use crate::a::blocking_error::BlockingError;
use crate::a::entry_id::EntryId;
use crate::b::hint_plan::HintPlan;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::a::residency_error_index::ResidencyErrorIndex;
use crate::b::join_failed::join_failed;
use crate::j::impl_index_residency_read_entries_auto::a::locate_hints::locate_hints;
use crate::c::plan_hints::plan_hints;
use crate::b::read_blocking::read_blocking;
use std::clone::Clone;
use std::convert::AsRef;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

impl IndexResidency {
    /// Like `read_entries`, but the hint ranges are requested from the index.
    pub(crate) async fn read_entries_auto(
        &self,
        ids: &[EntryId],
    ) -> Result<Vec<OwnedPayload>, ResidencyErrorIndex> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let index = self.index()?;
        let inner = Arc::clone(&self.inner);
        let ids = ids.to_vec();
        read_blocking(move || {
                let spans = locate_hints(index.as_ref(), &ids);
                inner.apply(&plan_hints(&spans));
                InnerIndex::read_all(index.as_ref(), &ids)
            })
            .await
            .map_err(join_failed)
    }
}
