use crate::a::model_config_error::ModelConfigError;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use std::clone::Clone;
use std::convert::Into;
use std::string::ToString;
use crate::a::model_config_error::ModelConfigError::Incompatible;

#[test]
fn error_display_stringsModel() {
    assert_eq!(
        RegistryError::UnsupportedArchitecture("foo".into()).to_string(),
        "nicht unterstützte Architektur: foo"
    );
    assert_eq!(
        RegistryError::Load { architecture : "bert".into(), reason : "kaputt".into() }
        .to_string(), "Encoder-Laden fehlgeschlagen (bert): kaputt"
    );
    let inner = Incompatible {
        reason: "x".into(),
    };
    assert_eq!(RegistryError::Config(inner.clone()).to_string(), inner.to_string());
}
