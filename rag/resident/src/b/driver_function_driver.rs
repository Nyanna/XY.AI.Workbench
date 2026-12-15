use crate::a::module_owner_driver::ModuleOwnerDriver;
use cudarc::driver::sys;
use std::string::String;
use std::sync::Arc;
use cudarc::driver::sys::CUfunction;

/// A kernel entry point; keeps its module loaded for as long as it lives.
pub(crate) struct DriverFunctionDriver {
    pub(crate) symbol: String,
    pub(crate) raw: CUfunction,
    pub(crate) module: Arc<ModuleOwnerDriver>,
}
