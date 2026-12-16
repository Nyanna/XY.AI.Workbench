use std::mem::size_of;
use crate::a::kernel_params::KernelParams;

pub(crate) const PARAMS_SIZE: usize = size_of::<KernelParams>();
