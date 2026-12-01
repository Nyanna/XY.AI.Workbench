use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;

pub(crate) fn on() -> ValueCapability {
        ValueCapability::new("on")
    }
