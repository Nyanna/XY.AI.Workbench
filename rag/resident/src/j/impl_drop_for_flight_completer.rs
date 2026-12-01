use crate::i::flight_completer::FlightCompleter;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::f::task::Task;
use std::cmp::Eq;
use std::hash::Hash;
use std::ops::Drop;
use std::option::Option::Some;

impl<K: Eq + Hash, V, E> Drop for FlightCompleter<K, V, E> {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            self.shared.remove_if_current(&self.key, self.id);
            task.cancel();
        }
    }
}
