use crate::a::words_per_chunk::WORDS_PER_CHUNK;
use std::boxed::Box;
use std::option::Option;
use std::collections::btree_map::Iter;

pub(crate) struct BitIter<'a> {
    pub(crate) chunks: Iter<'a, u64, Box<[u64; WORDS_PER_CHUNK]>>,
    pub(crate) chunk: u64,
    pub(crate) words: Option<&'a [u64; WORDS_PER_CHUNK]>,
    pub(crate) word: usize,
    pub(crate) bits: u64,
}
