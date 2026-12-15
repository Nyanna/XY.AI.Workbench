use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::device_handle::DeviceHandle;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_policy::TestPolicy;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::sync::atomic::Ordering;
use crate::a::resource_kind::ResourceKind::Scorer;
use std::sync::atomic::Ordering::SeqCst;

impl PathPolicy for TestPolicy {
    fn select(
        &self,
        req: &ResourceRequirements,
        _caps: &CapabilitySet,
        _device: DeviceHandle,
    ) -> Option<ComputePath> {
        self.calls.fetch_add(1, SeqCst);
        (req.kind() == Scorer).then(|| self.answer.clone())
    }
}
