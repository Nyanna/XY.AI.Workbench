use crate::c::entry_set::EntrySet;
use std::hash::Hash;
use std::hash::Hasher;

impl Hash for EntrySet {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.len.hash(state);
        for run in self.run_slice().iter() {
            run.hash(state);
        }
    }
}
