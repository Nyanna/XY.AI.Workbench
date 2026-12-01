use crate::b::driver_function_driver::DriverFunctionDriver;
use std::marker::Send;

unsafe impl Send for DriverFunctionDriver {}
