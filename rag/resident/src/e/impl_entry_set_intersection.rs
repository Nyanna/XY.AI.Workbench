use crate::c::entry_set::EntrySet;
use crate::a::run::Run;
use std::cmp::Ord;
use std::vec::Vec;

impl EntrySet {
    pub(crate) fn intersection(&self, other: &EntrySet) -> EntrySet {
        if self.is_empty() || other.is_empty() {
            return EntrySet::empty();
        }
        let a = self.run_slice();
        let b = other.run_slice();
        let mut out: Vec<Run> = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            let lo = a[i].0.max(b[j].0);
            let hi = a[i].1.min(b[j].1);
            if lo <= hi {
                out.push((lo, hi));
            }
            if a[i].1 < b[j].1 {
                i += 1;
            } else {
                j += 1;
            }
        }
        Self::from_normalized(out)
    }
}
