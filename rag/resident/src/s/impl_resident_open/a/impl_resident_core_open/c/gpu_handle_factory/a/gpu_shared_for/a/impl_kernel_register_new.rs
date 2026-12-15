use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::c::kernel_compiler::KernelCompiler;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::c::module_loader::ModuleLoader;
use crate::f::slot_kernel_register::SlotKernelRegister;
use std::collections::HashMap;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;

impl KernelRegister {
    pub(crate) fn new(
        device: DeviceHandle,
        compiler: Arc<dyn KernelCompiler>,
        loader: Arc<dyn ModuleLoader>,
        library: LibraryKernelSource,
    ) -> KernelRegister {
        let capability = match device {
            GpuHandle(_) => loader.device_capability(),
            CpuHandle => None,
        };
        KernelRegister {
            device,
            capability,
            compiler,
            loader,
            library,
            sources: Mutex::new(HashMap::new()),
            slots: Mutex::new(HashMap::new()),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_kernel_register_new.rs"]
mod tests;
