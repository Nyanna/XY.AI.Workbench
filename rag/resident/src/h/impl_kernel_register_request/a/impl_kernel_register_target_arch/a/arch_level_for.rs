use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;

pub(crate) fn arch_level_for(cc: ComputeCapability) -> ArchLevel {
    match (cc.major, cc.minor) {
        (6, 1) => Sm61,
        (7, 0) => Sm70,
        (7, 5) => Sm75,
        (8, 0) => Sm80,
        (8, 6) => Sm86,
        (8, 9) => Sm89,
        _ => Sm75,
    }
}
