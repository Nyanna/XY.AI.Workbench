use crate::g::flight_load::FlightLoad;
use crate::f::task::Task;

impl<V, E> FlightLoad<V, E> {
    pub(crate) fn task(&self) -> &Task<(), V, E> {
        &self.task
    }
}
