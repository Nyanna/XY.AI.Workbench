use crate::a::kernel_params::KernelParams;
use std::mem::size_of;

pub(crate) const PARAMS_SIZE: usize = size_of::<KernelParams>();
