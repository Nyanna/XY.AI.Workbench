use crate::b::bit_iter::BitIter;
use crate::c::entry_set::EntrySet;
use crate::c::iter_inner::IterInner;
use crate::a::raw_entry_id::RawEntryId;
use crate::b::repr::Repr;
use std::iter::Iterator;
use std::option::Option::None;

impl EntrySet {
    pub(crate) fn iter(&self) -> impl Iterator<Item = RawEntryId> + '_ {
        match &self.repr {
            Repr::Runs(v) => {
                IterInner::Runs {
                    runs: v.iter(),
                    cur: None,
                }
            }
            Repr::Bitmap(m) => {
                IterInner::Bitmap(BitIter {
                    chunks: m.iter(),
                    chunk: 0,
                    words: None,
                    word: 0,
                    bits: 0,
                })
            }
        }
    }
}
