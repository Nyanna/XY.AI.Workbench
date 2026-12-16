use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::i::flight_completer::FlightCompleter;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::f::task::Task;
use std::cmp::Eq;
use std::hash::Hash;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use tracing::warn;

impl<K: Eq + Hash, V, E> FlightCompleter<K, V, E> {
    /// Removes the own map entry, then sets the result and wakes the waiters.
    pub(crate) fn finish(mut self, result: Result<V, E>) {
        let Some(task) = self.task.take() else {
            return;
        };
        self.shared.remove_if_current(&self.key, self.id);
        match task.claim() {
            Ok(()) => {
                if let Err(error) = task.complete(result) {
                    tracing::warn!(error = ? error, "single_flight complete rejected");
                }
            }
            Err(error) => {
                tracing::warn!(error = ? error, "single_flight claim rejected");
            }
        }
    }
}
