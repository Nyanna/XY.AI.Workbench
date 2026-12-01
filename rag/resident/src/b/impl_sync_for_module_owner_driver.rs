use crate::a::module_owner_driver::ModuleOwnerDriver;
use std::marker::Sync;

unsafe impl Sync for ModuleOwnerDriver {}
