use crate::c::gap::Gap;
use crate::d::gap_guard::GapGuard;
use crate::a::kernel_mode::KernelMode;

impl<'g> GapGuard<'g> {
    pub(crate) fn enter(gap: &'g Gap<'_>, mode: KernelMode) -> GapGuard<'g> {
        GapGuard { gap, mode }
    }
}
