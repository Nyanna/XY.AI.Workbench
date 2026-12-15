use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_entry::FlightEntry;
use crate::g::flight_load::FlightLoad;
use crate::a::flight_role::FlightRole;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::i::single_flight::SingleFlight;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::Eq;
use std::default::Default;
use std::fmt::Debug;
use std::hash::Hash;
use std::mem::drop;
use std::ops::FnOnce;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tracing::debug;
use crate::a::flight_role::FlightRole::Joiner;
use crate::a::flight_role::FlightRole::Starter;
use std::sync::atomic::Ordering::Relaxed;

impl<K: Eq + Hash + Clone + Debug, V, E> SingleFlight<K, V, E> {
    /// Joins the running flight for `key`, or registers a new one and calls `start` once.
    /// `start` must not block on the load itself and may call `finish` later.
    pub(crate) fn join_or_start<S>(&self, key: K, start: S) -> FlightLoad<V, E>
    where
        S: FnOnce(FlightCompleter<K, V, E>),
    {
        let (flight, completer) = {
            let mut flights = lock(&self.shared.flights);
            if let Some(entry) = flights.get(&key) {
                let flight = FlightLoad {
                    role: Joiner,
                    task: entry.task.clone(),
                };
                drop(flights);
                debug!(key = ? key, "single_flight joiner");
                return flight;
            }
            let id = self.shared.next_id.fetch_add(1, Relaxed);
            let task = Task::new((), TaskParams::default());
            flights
                .insert(
                    key.clone(),
                    FlightEntry {
                        id,
                        task: task.clone(),
                    },
                );
            let completer = FlightCompleter {
                shared: Arc::clone(&self.shared),
                key,
                id,
                task: Some(task.clone()),
            };
            (
                FlightLoad {
                    role: Starter,
                    task,
                },
                completer,
            )
        };
        start(completer);
        flight
    }
}
