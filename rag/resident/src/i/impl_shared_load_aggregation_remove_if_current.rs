use crate::g::flight_entry::FlightEntry;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::a::lock::lock;
use std::cmp::Eq;
use std::hash::Hash;

impl<K: Eq + Hash, V, E> SharedLoadAggregation<K, V, E> {
    pub(crate) fn remove_if_current(&self, key: &K, id: u64) {
        let mut flights = lock(&self.flights);
        if flights.get(key).is_some_and(|entry| entry.id == id) {
            flights.remove(key);
        }
    }
}
