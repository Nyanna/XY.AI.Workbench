use crate::g::flight_entry::FlightEntry;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

pub(crate) struct SharedLoadAggregation<K, V, E> {
    pub(crate) next_id: AtomicU64,
    pub(crate) flights: Mutex<HashMap<K, FlightEntry<V, E>>>,
}
