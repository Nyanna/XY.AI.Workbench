use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::a::encoder_key::encoder_key;
use crate::a::device_kind::DeviceKind as DeviceClass;

#[test]
fn key_format_per_class() {
    assert_eq!(encoder_key("bert", DeviceClass::GpuKind), "bert:gpu");
    assert_eq!(encoder_key("bert", DeviceClass::CpuKind), "bert:cpu");
}
