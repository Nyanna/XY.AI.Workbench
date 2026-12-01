use crate::c::entry_set::EntrySet;
use std::default::Default;

impl Default for EntrySet {
    fn default() -> Self {
        EntrySet::empty()
    }
}
