#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use std::option::Option::Some;
use std::string::ToString;

impl MockEngine {
    pub(crate) fn failing_activate(mut self, reason: &str) -> Self {
        self.activate_error = Some(reason.to_string());
        self
    }
}
