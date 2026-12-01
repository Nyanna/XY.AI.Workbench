use crate::i::single_flight::SingleFlight;
use std::clone::Clone;
use std::cmp::Eq;
use std::default::Default;
use std::fmt::Debug;
use std::hash::Hash;

impl<K: Eq + Hash + Clone + Debug, V, E> Default for SingleFlight<K, V, E> {
    fn default() -> Self {
        Self::new()
    }
}
