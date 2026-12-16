use crate::g::kernel_register::KernelRegister;

impl KernelRegister {
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
