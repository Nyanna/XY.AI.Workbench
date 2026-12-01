use crate::a::compute_capability::ComputeCapability;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::fake_probe::FakeProbe;
use std::borrow::ToOwned;
use std::option::Option::Some;

pub(crate) fn reference_probe() -> FakeProbe {
    FakeProbe {
        cc: Some(ComputeCapability::new(7, 5)),
        name: Some("NVIDIA GeForce GTX 1660 SUPER".to_owned()),
    }
}
