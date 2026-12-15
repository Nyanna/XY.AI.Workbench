use crate::c::entry_set::EntrySet;
use crate::b::repr::Repr;
use std::vec::Vec;
use crate::b::repr::Repr::Runs;

impl EntrySet {
    pub(crate) fn empty() -> Self {
        EntrySet {
            repr: Runs(Vec::new()),
            len: 0,
        }
    }
}
