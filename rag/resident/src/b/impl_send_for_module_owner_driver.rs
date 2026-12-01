use crate::a::module_owner_driver::ModuleOwnerDriver;
use std::marker::Send;

unsafe impl Send for ModuleOwnerDriver {}
