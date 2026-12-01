use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;

impl CapabilitySet {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
