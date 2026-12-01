use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::vec::Vec;

#[derive(Clone, Debug)]
pub(crate) struct BatchInputs {
    pub(crate) regions: Vec<RegionHandle>,
}
