#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::boom::Boom;
use std::fmt;

impl fmt::Display for Boom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "boom")
    }
}
