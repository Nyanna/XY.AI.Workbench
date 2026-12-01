use crate::b::bit_iter::BitIter;
use crate::a::chunk_bits::CHUNK_BITS;
use crate::a::raw_entry_id::RawEntryId;
use crate::a::words_per_chunk::WORDS_PER_CHUNK;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;

impl Iterator for BitIter<'_> {
    type Item = RawEntryId;

    fn next(&mut self) -> Option<RawEntryId> {
        loop {
            if self.bits != 0 {
                let tz = self.bits.trailing_zeros() as u64;
                self.bits &= self.bits - 1;
                return Some((self.chunk << CHUNK_BITS) | (self.word as u64 * 64 + tz));
            }
            if let Some(words) = self.words {
                self.word += 1;
                if self.word < WORDS_PER_CHUNK {
                    self.bits = words[self.word];
                    continue;
                }
            }
            let (k, w) = self.chunks.next()?;
            self.chunk = *k;
            self.words = Some(&**w);
            self.word = 0;
            self.bits = w[0];
        }
    }
}
