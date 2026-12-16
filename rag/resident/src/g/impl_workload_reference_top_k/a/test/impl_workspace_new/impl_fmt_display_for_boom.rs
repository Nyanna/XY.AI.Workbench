use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::boom::Boom;
use std::fmt;

impl Display for Boom {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "boom")
    }
}
