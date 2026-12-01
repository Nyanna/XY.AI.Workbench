use crate::b::driver_function_driver::DriverFunctionDriver;
use std::marker::Sync;

unsafe impl Sync for DriverFunctionDriver {}
