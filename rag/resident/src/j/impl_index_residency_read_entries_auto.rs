use crate::a::access_method::AccessMethod;
use crate::a::blocking_error::BlockingError;
use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::b::hint_plan::HintPlan;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::a::residency_error_index::ResidencyErrorIndex;
use crate::a::span::Span;
use crate::b::join_failed::join_failed;
use crate::c::plan_hints::plan_hints;
use crate::b::read_blocking::read_blocking;
use log::warn;
use std::clone::Clone;
use std::convert::AsRef;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::access_method::AccessMethod::Range;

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

pub(crate) fn locate_hints(index: &dyn Index, ids: &[EntryId]) -> Vec<Option<Span>> {
    let none = vec![None; ids.len()];
    let (Some(min), Some(max)) = (ids.iter().min().copied(), ids.iter().max().copied())
    else {
        return none;
    };
    if !index.access_methods().contains(&Range) {
        return none;
    }
    let ranges = match index.byte_ranges(min, max) {
        Ok(ranges) => ranges,
        Err(err) => {
            warn!("byte range lookup failed: {err}");
            return none;
        }
    };
    ids.iter()
        .map(|id| {
            let pos = ranges.partition_point(|r| r.first.0 <= id.0);
            let range: &ByteRange = ranges.get(pos.checked_sub(1)?)?;
            (id.0 < range.first.0.saturating_add(range.count))
                .then_some((range.offset, range.len))
        })
        .collect()
}
