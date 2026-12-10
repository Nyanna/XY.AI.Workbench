#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::expand_struct::Expand;
use crate::b::expand_step::ExpandStep;
use crate::a::resource_kind::ResourceKind;
use std::marker::Send;
use std::ops::FnMut;

impl<F: FnMut(&[ResourceKind]) -> bool + Send> ExpandStep for Expand<F> {
    fn expand_next(&mut self) -> bool {
        self.expand_with_hints(&[])
    }

    fn expand_with_hints(&mut self, hints: &[ResourceKind]) -> bool {
        (self.0)(hints)
    }
}
