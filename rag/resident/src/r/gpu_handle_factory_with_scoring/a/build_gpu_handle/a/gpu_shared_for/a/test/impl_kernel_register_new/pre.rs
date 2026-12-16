use crate::a::arch_level::ArchLevel;
use crate::a::arch_level::ArchLevel::Sm75;

pub(crate) static PRE: &[(ArchLevel, &[u8])] = &[(Sm75, &[9, 9])];
