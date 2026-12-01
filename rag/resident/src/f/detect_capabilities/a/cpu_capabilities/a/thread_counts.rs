use std::cmp::Ord;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn thread_counts(logical_cores: usize) -> Vec<u32> {
    let n = u32::try_from(logical_cores.max(1)).unwrap_or(u32::MAX);
    let mut out = Vec::new();
    let mut p: u32 = 1;
    while p <= n {
        out.push(p);
        match p.checked_mul(2) {
            Some(next) => p = next,
            None => break,
        }
    }
    if out.last() != Some(&n) {
        out.push(n);
    }
    out
}

#[cfg(test)]
#[path = "test/thread_counts.rs"]
mod tests;
