use crate::c::entry_set::EntrySet;
use std::cmp::PartialEq;
use std::ops::Deref;

impl PartialEq for EntrySet {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && *self.run_slice() == *other.run_slice()
    }
}
