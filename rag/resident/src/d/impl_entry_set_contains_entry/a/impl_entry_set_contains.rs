use crate::a::chunk_bits::CHUNK_BITS;
use crate::c::entry_set::EntrySet;
use crate::a::raw_entry_id::RawEntryId;
use crate::b::repr::Repr;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use crate::b::repr::Repr::Bitmap;
use crate::b::repr::Repr::Runs;

impl EntrySet {
    pub(crate) fn contains(&self, id: RawEntryId) -> bool {
        match &self.repr {
            Runs(v) => {
                let idx = v.partition_point(|&(s, _)| s <= id);
                idx > 0 && v[idx - 1].1 >= id
            }
            Bitmap(m) => {
                let mask = (1u64 << CHUNK_BITS) - 1;
                match m.get(&(id >> CHUNK_BITS)) {
                    Some(w) => {
                        let off = id & mask;
                        (w[(off >> 6) as usize] >> (off & 63)) & 1 == 1
                    }
                    None => false,
                }
            }
        }
    }
}
