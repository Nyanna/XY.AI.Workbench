use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::marker::Copy;

#[derive(Clone, Copy, Debug)]
pub(crate) struct BatchInput {
    pub(crate) region: RegionHandle,
}
