use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;

pub(crate) fn arch_level_for(cc: ComputeCapability) -> ArchLevel {
    match (cc.major, cc.minor) {
        (6, 1) => ArchLevel::Sm61,
        (7, 0) => ArchLevel::Sm70,
        (7, 5) => ArchLevel::Sm75,
        (8, 0) => ArchLevel::Sm80,
        (8, 6) => ArchLevel::Sm86,
        (8, 9) => ArchLevel::Sm89,
        _ => ArchLevel::Sm75,
    }
}
