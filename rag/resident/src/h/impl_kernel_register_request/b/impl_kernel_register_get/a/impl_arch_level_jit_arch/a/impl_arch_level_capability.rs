use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use crate::a::arch_level::ArchLevel::Sm61;
use crate::a::arch_level::ArchLevel::Sm70;
use crate::a::arch_level::ArchLevel::Sm75;
use crate::a::arch_level::ArchLevel::Sm80;
use crate::a::arch_level::ArchLevel::Sm86;
use crate::a::arch_level::ArchLevel::Sm89;

impl ArchLevel {
    pub(crate) fn capability(self) -> ComputeCapability {
        let (major, minor) = match self {
            Sm61 => (6, 1),
            Sm70 => (7, 0),
            Sm75 => (7, 5),
            Sm80 => (8, 0),
            Sm86 => (8, 6),
            Sm89 => (8, 9),
        };
        ComputeCapability::new(major, minor)
    }
}
