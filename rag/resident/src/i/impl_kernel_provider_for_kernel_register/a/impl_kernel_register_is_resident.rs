use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::c::gpu_kernel::GpuKernel;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::f::slot_kernel_register::SlotKernelRegister;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl KernelRegister {
    /// Library kernels have no slot: they exist once the library source knows them.
    pub(crate) fn is_resident(&self, name: &str, dtype: DTypeD) -> bool {
        if lock(&self.sources).contains_key(name) {
            return lock(&self.slots)
                .iter()
                .any(|(key, slot)| {
                    key.name == name && key.dtype == dtype
                        && matches!(slot, SlotKernelRegister::Ready(_))
                });
        }
        self.library.get(name).is_ok()
    }
}
