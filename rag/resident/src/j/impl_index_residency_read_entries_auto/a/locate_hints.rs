use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::span::Span;
use crate::a::access_method::AccessMethod::Range;
use log::warn;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;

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
