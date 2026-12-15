use crate::c::combination::Combination;
use std::collections::HashMap;
use std::option::Option;

pub(crate) struct MockBackendCalibration {
    pub(crate) table: HashMap<Combination, (f64, u64)>,
    pub(crate) fatal_on: Option<Combination>,
    pub(crate) unavailable_time: bool,
}
