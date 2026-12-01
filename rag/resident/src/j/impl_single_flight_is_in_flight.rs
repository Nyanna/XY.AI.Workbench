use crate::g::flight_entry::FlightEntry;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::i::single_flight::SingleFlight;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::Eq;
use std::fmt::Debug;
use std::hash::Hash;

impl<K: Eq + Hash + Clone + Debug, V, E> SingleFlight<K, V, E> {
    pub(crate) fn is_in_flight(&self, key: &K) -> bool {
        lock(&self.shared.flights).contains_key(key)
    }
}
