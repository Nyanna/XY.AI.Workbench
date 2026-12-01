use crate::g::flight_load::FlightLoad;
use crate::a::flight_role::FlightRole;
use crate::f::task::Task;
use std::clone::Clone;

impl<V, E> Clone for FlightLoad<V, E> {
    fn clone(&self) -> Self {
        Self {
            role: self.role,
            task: self.task.clone(),
        }
    }
}
