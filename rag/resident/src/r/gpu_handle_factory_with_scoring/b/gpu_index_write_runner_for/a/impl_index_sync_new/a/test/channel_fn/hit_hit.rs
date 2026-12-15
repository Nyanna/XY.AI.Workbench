use crate::a::addr::Addr;
use crate::b::kernel_hit::KernelHit;

pub(crate) fn hitHit(n: u64) -> KernelHit {
    KernelHit {
        addr: Addr(n),
        score: n as f32,
    }
}
