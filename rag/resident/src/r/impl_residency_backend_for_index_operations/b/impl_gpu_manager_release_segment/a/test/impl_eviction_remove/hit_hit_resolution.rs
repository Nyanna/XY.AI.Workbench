use crate::a::addr::Addr;
use crate::b::kernel_hit::KernelHit;

pub(crate) fn hitHitResolution(addr: u64, score: f32) -> KernelHit {
    KernelHit {
        addr: Addr(addr),
        score,
    }
}
