use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;

pub(crate) fn thread_count() -> AxisCapability {
        AxisCapability::new("thread_count")
    }
