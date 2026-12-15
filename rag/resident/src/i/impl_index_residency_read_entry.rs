use crate::a::advice::AdviceAdvice;
use crate::a::blocking_error::BlockingError;
use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::b::payload_index::PayloadIndex;
use crate::a::residency_error_index::ResidencyErrorIndex;
use crate::b::join_failed::join_failed;
use crate::b::read_blocking::read_blocking;
use std::convert::From;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result;
use crate::a::advice::AdviceAdvice::WillNeed;

impl IndexResidency {
    /// Reads a single entry; `hint` is the entry's hint range, if known.
    pub(crate) async fn read_entry(
        &self,
        id: EntryId,
        hint: Option<ByteRange>,
    ) -> Result<OwnedPayload, ResidencyErrorIndex> {
        let index = self.index()?;
        if let Some(range) = hint {
            self.inner.hint(range.offset, range.len, WillNeed);
        }
        read_blocking(move || OwnedPayload::from(index.read(id)))
            .await
            .map_err(join_failed)
    }
}
