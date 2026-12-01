use crate::f::task::Task;

pub(crate) struct FlightEntry<V, E> {
    pub(crate) id: u64,
    pub(crate) task: Task<(), V, E>,
}
