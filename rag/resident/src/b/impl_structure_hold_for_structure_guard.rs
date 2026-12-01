use crate::a::structure_guard::StructureGuard;
use crate::a::structure_hold::StructureHold;

impl StructureHold for StructureGuard<'_> {}
