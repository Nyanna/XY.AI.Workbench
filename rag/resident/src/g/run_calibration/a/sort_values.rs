use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::clone::Clone;
use std::cmp::Ord;
use std::collections::BTreeSet;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn sort_values(set: &BTreeSet<ValueCapability>) -> Vec<ValueCapability> {
    let mut numeric: Vec<(u64, ValueCapability)> = Vec::new();
    let mut other: Vec<ValueCapability> = Vec::new();
    for v in set {
        let s = v.as_str();
        let parsed = if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
            s.parse::<u64>().ok()
        } else {
            None
        };
        match parsed {
            Some(n) => numeric.push((n, v.clone())),
            None => other.push(v.clone()),
        }
    }
    numeric.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    other.sort_by(|a, b| a.as_str().as_bytes().cmp(b.as_str().as_bytes()));
    numeric.into_iter().map(|(_, v)| v).chain(other).collect()
}

#[cfg(test)]
#[path = "test/sort_values.rs"]
mod tests;
