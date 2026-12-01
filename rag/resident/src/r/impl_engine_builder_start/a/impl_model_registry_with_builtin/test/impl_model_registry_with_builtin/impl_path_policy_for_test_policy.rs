use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::device_handle::DeviceHandle;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::test_policy::TestPolicy;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::sync::atomic::Ordering;

impl PathPolicy for TestPolicy {
    fn select(
        &self,
        req: &ResourceRequirements,
        _caps: &CapabilitySet,
        _device: DeviceHandle,
    ) -> Option<ComputePath> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        (req.kind() == ResourceKind::Scorer).then(|| self.answer.clone())
    }
}
