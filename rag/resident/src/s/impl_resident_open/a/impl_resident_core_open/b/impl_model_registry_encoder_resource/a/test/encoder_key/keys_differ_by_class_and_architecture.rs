use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::a::encoder_key::encoder_key;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::Cpu;

#[test]
fn keys_differ_by_class_and_architecture() {
    let a = encoder_key("bert", Cpu);
    assert_eq!(a, encoder_key("bert", DeviceClass::Cpu));
    assert_ne!(a, encoder_key("bert", DeviceClass::Gpu));
    assert_ne!(a, encoder_key("other", DeviceClass::Cpu));
}
