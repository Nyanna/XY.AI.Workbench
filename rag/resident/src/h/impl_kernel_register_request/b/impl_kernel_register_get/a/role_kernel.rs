use crate::e::flight_kernel::FlightKernel;
use std::sync::Arc;

pub(crate) enum RoleKernel {
    Lead(Arc<FlightKernel>),
    Wait(Arc<FlightKernel>),
}
