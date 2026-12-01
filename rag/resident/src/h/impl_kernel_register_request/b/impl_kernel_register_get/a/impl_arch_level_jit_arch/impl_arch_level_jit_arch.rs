use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use std::string::String;

impl ArchLevel {
    pub(crate) fn jit_arch(self) -> String {
        self.capability().jit_arch()
    }
}

#[cfg(test)]
#[path = "test/impl_arch_level_jit_arch.rs"]
mod tests;
