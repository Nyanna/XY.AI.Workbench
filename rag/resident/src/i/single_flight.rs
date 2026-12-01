use crate::h::shared_load_aggregation::SharedLoadAggregation;
use std::sync::Arc;

/// Merges concurrent loads with equal keys into one flight. Cheap to clone.
pub(crate) struct SingleFlight<K, V, E> {
    pub(crate) shared: Arc<SharedLoadAggregation<K, V, E>>,
}

#[cfg(test)]
#[path = "test/single_flight.rs"]
mod tests;
