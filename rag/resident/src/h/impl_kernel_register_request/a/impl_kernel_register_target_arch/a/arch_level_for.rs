use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use crate::a::arch_level::ArchLevel::Sm61;
use crate::a::arch_level::ArchLevel::Sm70;
use crate::a::arch_level::ArchLevel::Sm75;
use crate::a::arch_level::ArchLevel::Sm80;
use crate::a::arch_level::ArchLevel::Sm86;
use crate::a::arch_level::ArchLevel::Sm89;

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
