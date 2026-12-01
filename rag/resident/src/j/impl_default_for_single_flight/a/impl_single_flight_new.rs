use crate::g::flight_entry::FlightEntry;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::i::single_flight::SingleFlight;
use std::clone::Clone;
use std::cmp::Eq;
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

impl<K: Eq + Hash + Clone + Debug, V, E> SingleFlight<K, V, E> {
    pub(crate) fn new() -> Self {
        Self {
            shared: Arc::new(SharedLoadAggregation {
                next_id: AtomicU64::new(0),
                flights: Mutex::new(HashMap::new()),
            }),
        }
    }
}
