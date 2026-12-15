use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::a::encoder_key::encoder_key;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn keys_differ_by_class_and_architecture() {
    let a = encoder_key("bert", CpuKind);
    assert_eq!(a, encoder_key("bert", DeviceClass::CpuKind));
    assert_ne!(a, encoder_key("bert", DeviceClass::GpuKind));
    assert_ne!(a, encoder_key("other", DeviceClass::CpuKind));
}
