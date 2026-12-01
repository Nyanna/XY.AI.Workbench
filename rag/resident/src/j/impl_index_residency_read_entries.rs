use crate::a::blocking_error::BlockingError;
use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::b::hint_plan::HintPlan;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::a::residency_error_index::ResidencyErrorIndex;
use crate::a::span::Span;
use crate::b::join_failed::join_failed;
use crate::c::plan_hints::plan_hints;
use crate::b::read_blocking::read_blocking;
use std::convert::AsRef;
use std::iter::Iterator;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl IndexResidency {
    /// Reads several entries in input order with an access pattern derived from their hints.
    pub(crate) async fn read_entries(
        &self,
        entries: &[(EntryId, Option<ByteRange>)],
    ) -> Result<Vec<OwnedPayload>, ResidencyErrorIndex> {
        if entries.is_empty() {
            return Ok(Vec::new());
        }
        let index = self.index()?;
        let spans: Vec<Option<Span>> = entries
            .iter()
            .map(|(_, hint)| hint.map(|r| (r.offset, r.len)))
            .collect();
        self.inner.apply(&plan_hints(&spans));
        let ids: Vec<EntryId> = entries.iter().map(|(id, _)| *id).collect();
        read_blocking(move || InnerIndex::read_all(index.as_ref(), &ids))
            .await
            .map_err(join_failed)
    }
}
