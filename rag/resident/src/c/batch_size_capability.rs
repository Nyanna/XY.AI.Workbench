use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;

pub(crate) fn batch_sizeCapability() -> AxisCapability {
        AxisCapability::new("batch_size")
    }
