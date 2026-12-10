use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncModelRegistry() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<LoadedEncoder>();
    assert_send_sync::<ModelRegistry>();
    assert_send_sync::<EncoderResource>();
    assert_send_sync::<RegistryError>();
}
