use crate::a::arch_level::ArchLevel::Sm75;
use crate::a::arch_level::ArchLevel;

pub(crate) static PRE: &[(ArchLevel, &[u8])] = &[(Sm75, &[9, 9])];
