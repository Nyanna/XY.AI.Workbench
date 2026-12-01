use crate::b::device_state::DeviceState;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct DriverQueryCuda {
    pub(crate) state: Option<Arc<DeviceState>>,
}
