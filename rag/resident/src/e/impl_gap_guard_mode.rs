use crate::d::gap_guard::GapGuard;
use crate::a::kernel_mode::KernelMode;

impl<'g> GapGuard<'g> {
    pub(crate) fn mode(&self) -> KernelMode {
        self.mode
    }
}
