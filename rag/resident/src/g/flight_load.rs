use crate::a::flight_role::FlightRole;
use crate::f::task::Task;

/// Handle to a running or finished flight. Clones refer to the same flight.
pub(crate) struct FlightLoad<V, E> {
    pub(crate) role: FlightRole,
    pub(crate) task: Task<(), V, E>,
}
