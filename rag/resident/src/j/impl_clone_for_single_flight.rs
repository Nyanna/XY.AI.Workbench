use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::i::single_flight::SingleFlight;
use std::clone::Clone;
use std::sync::Arc;

impl<K, V, E> Clone for SingleFlight<K, V, E> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}
