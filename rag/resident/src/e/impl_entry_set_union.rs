use crate::c::entry_set::EntrySet;
use crate::a::run::Run;
use crate::b::coalesce::coalesce;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::vec::Vec;

impl EntrySet {
    pub(crate) fn union(&self, other: &EntrySet) -> EntrySet {
        if other.is_empty() {
            return self.clone();
        }
        if self.is_empty() {
            return other.clone();
        }
        let a = self.run_slice();
        let b = other.run_slice();
        let mut merged: Vec<Run> = Vec::with_capacity(a.len() + b.len());
        let (mut i, mut j) = (0, 0);
        while i < a.len() || j < b.len() {
            if j >= b.len() || (i < a.len() && a[i] <= b[j]) {
                merged.push(a[i]);
                i += 1;
            } else {
                merged.push(b[j]);
                j += 1;
            }
        }
        Self::from_normalized(coalesce(merged))
    }
}

#[cfg(test)]
#[path = "test/impl_entry_set_union.rs"]
mod tests;
