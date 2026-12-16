use crate::c::entry_set::EntrySet;
use crate::b::repr::Repr::Runs;
use std::vec::Vec;

impl EntrySet {
    pub(crate) fn empty() -> Self {
        EntrySet {
            repr: Runs(Vec::new()),
            len: 0,
        }
    }
}
