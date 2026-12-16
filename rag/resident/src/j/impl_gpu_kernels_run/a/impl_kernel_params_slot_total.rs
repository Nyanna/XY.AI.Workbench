use crate::a::kernel_params::KernelParams;

impl KernelParams {
    pub(crate) fn slot_total(&self) -> u32 {
        self.tail.wrapping_sub(self.head)
    }
}
