use crate::c::gap::Gap;
use crate::a::kernel_mode::KernelMode;

/// Proof that a gap is open. Borrows the gap read-only and never closes it.
pub(crate) struct GapGuard<'g> {
    pub(crate) gap: &'g Gap<'g>,
    pub(crate) mode: KernelMode,
}
