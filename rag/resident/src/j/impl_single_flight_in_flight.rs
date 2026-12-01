use crate::g::flight_entry::FlightEntry;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::i::single_flight::SingleFlight;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::Eq;
use std::fmt::Debug;
use std::hash::Hash;

impl<K: Eq + Hash + Clone + Debug, V, E> SingleFlight<K, V, E> {
    /// Number of running flights (snapshot).
    pub(crate) fn in_flight(&self) -> usize {
        lock(&self.shared.flights).len()
    }
}
