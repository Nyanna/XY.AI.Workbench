use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;

impl ArchLevel {
    pub(crate) fn capability(self) -> ComputeCapability {
        let (major, minor) = match self {
            ArchLevel::Sm61 => (6, 1),
            ArchLevel::Sm70 => (7, 0),
            ArchLevel::Sm75 => (7, 5),
            ArchLevel::Sm80 => (8, 0),
            ArchLevel::Sm86 => (8, 6),
            ArchLevel::Sm89 => (8, 9),
        };
        ComputeCapability::new(major, minor)
    }
}
