use crate::g::kernel_register::KernelRegister;

impl KernelRegister {
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
#[path = "test/impl_kernel_register_is_empty.rs"]
mod tests;
