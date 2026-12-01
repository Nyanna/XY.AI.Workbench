use crate::g::flight_entry::FlightEntry;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::i::single_flight::SingleFlight;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::Eq;
use std::fmt::Debug;
use std::hash::Hash;
use std::iter::Iterator;
use std::vec::Vec;

impl<K: Eq + Hash + Clone + Debug, V, E> SingleFlight<K, V, E> {
    pub(crate) fn keys_in_flight(&self) -> Vec<K> {
        lock(&self.shared.flights).keys().cloned().collect()
    }
}

#[cfg(test)]
#[path = "test/impl_single_flight_keys_in_flight.rs"]
mod tests;
