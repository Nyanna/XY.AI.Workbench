use crate::g::flight_load::FlightLoad;
use crate::a::flight_role::FlightRole;

impl<V, E> FlightLoad<V, E> {
    pub(crate) fn role(&self) -> FlightRole {
        self.role
    }
}
