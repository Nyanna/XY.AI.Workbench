use crate::a::chunk_bits::CHUNK_BITS;
use crate::c::entry_set::EntrySet;
use crate::b::repr::Repr;
use crate::a::run::Run;
use crate::a::words_per_chunk::WORDS_PER_CHUNK;
use std::boxed::Box;
use std::cmp::PartialEq;
use std::collections::BTreeMap;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;
use crate::b::repr::Repr::Bitmap;
use crate::b::repr::Repr::Runs;

impl EntrySet {
    pub(crate) fn from_normalized(runs: Vec<Run>) -> Self {
        let len = runs.iter().map(|&(s, e)| (e - s) as u128 + 1).sum();
        let repr = if bitmap_worthwhile(&runs) {
            Bitmap(build_bitmap(&runs))
        } else {
            let mut runs = runs;
            runs.shrink_to_fit();
            Runs(runs)
        };
        EntrySet { repr, len }
    }
}

pub(crate) const CHUNK_BYTES: u128 = (WORDS_PER_CHUNK * 8) as u128;

pub(crate) const MIN_RUNS_FOR_BITMAP: usize = 64;

pub(crate) fn bitmap_worthwhile(runs: &[Run]) -> bool {
    if runs.len() < MIN_RUNS_FOR_BITMAP {
        return false;
    }
    let budget = runs.len() as u128 * 16;
    let mut bytes: u128 = 0;
    let mut last_chunk: Option<u64> = None;
    for &(s, e) in runs {
        let lo = s >> CHUNK_BITS;
        let hi = e >> CHUNK_BITS;
        let mut n = (hi - lo) as u128 + 1;
        if last_chunk == Some(lo) {
            n -= 1;
        }
        bytes += n * CHUNK_BYTES;
        if bytes >= budget {
            return false;
        }
        last_chunk = Some(hi);
    }
    true
}

pub(crate) fn build_bitmap(runs: &[Run]) -> BTreeMap<u64, Box<[u64; WORDS_PER_CHUNK]>> {
    let mut map: BTreeMap<u64, Box<[u64; WORDS_PER_CHUNK]>> = BTreeMap::new();
    let mask = (1u64 << CHUNK_BITS) - 1;
    for &(s, e) in runs {
        for c in (s >> CHUNK_BITS)..=(e >> CHUNK_BITS) {
            let lo = if c == s >> CHUNK_BITS { (s & mask) as usize } else { 0 };
            let hi = if c == e >> CHUNK_BITS {
                (e & mask) as usize
            } else {
                mask as usize
            };
            let words = map
                .entry(c)
                .or_insert_with(|| Box::new([0u64; WORDS_PER_CHUNK]));
            set_bits(words, lo, hi);
        }
    }
    map
}

pub(crate) fn set_bits(words: &mut [u64; WORDS_PER_CHUNK], lo: usize, hi: usize) {
    for wi in (lo / 64)..=(hi / 64) {
        let from = if wi == lo / 64 { lo % 64 } else { 0 };
        let to = if wi == hi / 64 { hi % 64 } else { 63 };
        let n = (to - from + 1) as u32;
        words[wi] |= (u64::MAX >> (64 - n)) << from;
    }
}
