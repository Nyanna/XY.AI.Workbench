use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::f::task::Task;
use std::cmp::Eq;
use std::hash::Hash;
use std::option::Option;
use std::sync::Arc;

/// Handed to the starter; settles the flight exactly once.
pub(crate) struct FlightCompleter<K: Eq + Hash, V, E> {
    pub(crate) shared: Arc<SharedLoadAggregation<K, V, E>>,
    pub(crate) key: K,
    pub(crate) id: u64,
    pub(crate) task: Option<Task<(), V, E>>,
}
