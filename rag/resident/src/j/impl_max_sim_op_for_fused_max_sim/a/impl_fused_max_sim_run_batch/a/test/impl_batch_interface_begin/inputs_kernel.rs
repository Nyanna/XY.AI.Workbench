use crate::c::batch_inputs::BatchInputs;
use crate::b::region_handle::RegionHandle;
use std::vec::Vec;

pub(crate) fn inputsKernel() -> BatchInputs {
    BatchInputs { regions: Vec::new() }
}
