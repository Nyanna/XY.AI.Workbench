use crate::c::entry_set::EntrySet;
use crate::b::repr::Repr;
use std::vec::Vec;

impl EntrySet {
    pub(crate) fn empty() -> Self {
        EntrySet {
            repr: Repr::Runs(Vec::new()),
            len: 0,
        }
    }
}
