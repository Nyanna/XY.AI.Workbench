use crate::a::generation::Generation;
use std::option::Option;

impl Generation {
    /// Successor; `None` on overflow (no wrapping).
    pub(crate) fn next(self) -> Option<Generation> {
        self.0.checked_add(1).map(Generation)
    }
}

#[cfg(test)]
#[path = "test/impl_generation_next.rs"]
mod tests;
