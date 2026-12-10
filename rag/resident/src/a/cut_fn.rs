use std::cmp::PartialEq;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::vec::Vec;

/// Keeps the first `n` ids. A special last token is preserved as the final element.
pub(crate) fn cut(mut ids: Vec<u32>, special: &[u32], n: usize) -> Vec<u32> {
    if ids.len() <= n {
        return ids;
    }
    let last_is_special = n >= 1 && special.last() == Some(&1);
    let last = ids[ids.len() - 1];
    ids.truncate(n);
    if last_is_special {
        ids[n - 1] = last;
    }
    ids
}
