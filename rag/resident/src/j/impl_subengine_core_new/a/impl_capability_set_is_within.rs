use crate::c::capability_set::CapabilitySet;

impl CapabilitySet {
    /// True iff self is a subset of `upper`.
    pub(crate) fn is_within(&self, upper: &CapabilitySet) -> bool {
        upper.satisfies(self)
    }
}

#[cfg(test)]
#[path = "test/impl_capability_set_is_within.rs"]
mod tests;
