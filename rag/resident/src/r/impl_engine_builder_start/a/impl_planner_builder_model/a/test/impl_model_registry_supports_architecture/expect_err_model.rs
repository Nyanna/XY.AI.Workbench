use crate::d::loaded_encoder::LoadedEncoder;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn expect_errModel(result: Result<LoadedEncoder, RegistryError>) -> RegistryError {
    match result {
        Ok(_) => panic!("expected an error"),
        Err(e) => e,
    }
}
