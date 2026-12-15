use crate::a::chunk_bits::CHUNK_BITS;
use crate::c::entry_set::EntrySet;
use crate::b::repr::Repr;
use crate::a::run::Run;
use crate::a::words_per_chunk::WORDS_PER_CHUNK;
use std::borrow::Cow;
use std::boxed::Box;
use std::collections::BTreeMap;
use std::iter::Iterator;
use std::ops::FnMut;
use std::option::Option::Some;
use std::vec::Vec;
use crate::b::repr::Repr::Bitmap;
use crate::b::repr::Repr::Runs;
use std::borrow::Cow::Borrowed;
use std::borrow::Cow::Owned;

impl EntrySet {
    pub(crate) fn run_slice(&self) -> Cow<'_, [Run]> {
        match &self.repr {
            Runs(v) => Borrowed(v),
            Bitmap(m) => Owned(bitmap_runs(m)),
        }
    }
}

pub(crate) fn bitmap_runs(map: &BTreeMap<u64, Box<[u64; WORDS_PER_CHUNK]>>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let mut push = |s: u64, e: u64| match out.last_mut() {
        Some(last) if last.1 != u64::MAX && last.1 + 1 == s => last.1 = e,
        _ => out.push((s, e)),
    };
    for (&c, words) in map {
        for (wi, &w) in words.iter().enumerate() {
            let base = (c << CHUNK_BITS) + (wi as u64) * 64;
            let mut pos = 0u32;
            while pos < 64 {
                let rest = w >> pos;
                if rest == 0 {
                    break;
                }
                let s = pos + rest.trailing_zeros();
                let len = (!(w >> s)).trailing_zeros();
                push(base + s as u64, base + (s + len - 1) as u64);
                pos = s + len;
            }
        }
    }
    out
}
