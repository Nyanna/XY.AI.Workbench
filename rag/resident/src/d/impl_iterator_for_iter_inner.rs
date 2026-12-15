use crate::b::bit_iter::BitIter;
use crate::c::iter_inner::IterInner;
use crate::a::raw_entry_id::RawEntryId;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::iter_inner::IterInner::Bitmap;
use crate::c::iter_inner::IterInner::Runs;

impl Iterator for IterInner<'_> {
    type Item = RawEntryId;

    fn next(&mut self) -> Option<RawEntryId> {
        match self {
            Runs { runs, cur } => {
                loop {
                    if let Some((n, e)) = *cur {
                        *cur = if n == e { None } else { Some((n + 1, e)) };
                        return Some(n);
                    }
                    *cur = Some(*runs.next()?);
                }
            }
            Bitmap(b) => b.next(),
        }
    }
}
