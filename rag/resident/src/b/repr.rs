use crate::a::run::Run;
use crate::a::words_per_chunk::WORDS_PER_CHUNK;
use std::boxed::Box;
use std::clone::Clone;
use std::collections::BTreeMap;
use std::vec::Vec;

#[derive(Clone, Debug)]
pub(crate) enum Repr {
    /// Sorted, non-overlapping, non-adjacent inclusive runs.
    Runs(Vec<Run>),
    /// Sparse chunked bitmap keyed by `id >> CHUNK_BITS`; no empty chunks.
    Bitmap(BTreeMap<u64, Box<[u64; WORDS_PER_CHUNK]>>),
}
