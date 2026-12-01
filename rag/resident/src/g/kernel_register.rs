use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::c::kernel_compiler::KernelCompiler;
use crate::b::kernel_key::KernelKey;
use crate::b::kernel_source::KernelSource;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::c::module_loader::ModuleLoader;
use crate::f::slot_kernel_register::SlotKernelRegister;
use std::collections::HashMap;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct KernelRegister {
    pub(crate) device: DeviceHandle,
    pub(crate) capability: Option<ComputeCapability>,
    pub(crate) compiler: Arc<dyn KernelCompiler>,
    pub(crate) loader: Arc<dyn ModuleLoader>,
    pub(crate) library: LibraryKernelSource,
    pub(crate) sources: Mutex<HashMap<&'static str, KernelSource>>,
    pub(crate) slots: Mutex<HashMap<KernelKey, SlotKernelRegister>>,
}

#[cfg(test)]
#[path = "test/kernel_register.rs"]
mod tests;
