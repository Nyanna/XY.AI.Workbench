use crate::g::impl_model_registry_encoder_resource::a::encoder_key::encoder_key;
use crate::a::device_kind::DeviceKind as DeviceClass;

#[test]
fn keys_differ_by_class_and_architecture() {
    let a = encoder_key("bert", CpuKind);
    assert_eq!(a, encoder_key("bert", DeviceClass::CpuKind));
    assert_ne!(a, encoder_key("bert", DeviceClass::GpuKind));
    assert_ne!(a, encoder_key("other", DeviceClass::CpuKind));
}
