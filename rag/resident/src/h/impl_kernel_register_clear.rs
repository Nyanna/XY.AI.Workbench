use crate::e::flight_kernel::FlightKernel;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::f::slot_kernel_register::SlotKernelRegister;
use crate::a::lock::lock;

impl KernelRegister {
    pub(crate) fn clear(&self) -> usize {
        let mut slots = lock(&self.slots);
        let before = slots.len();
        slots.retain(|_, s| matches!(s, SlotKernelRegister::Pending(_)));
        before - slots.len()
    }
}
