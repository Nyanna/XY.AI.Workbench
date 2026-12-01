use crate::f::gpu_error::GpuError;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use std::clone::Clone;
use std::string::ToString;

#[test]
fn display_textsError() {
    assert_eq!(GpuError::NoDevice.to_string(), "keine nutzbare GPU");
    assert_eq!(
        GpuError::InvalidConfig("x".to_string()).to_string(),
        "ungültige GPU-Konfiguration: x"
    );
    assert_eq!(GpuError::Backend("boom".to_string()).to_string(), "GPU-Backend: boom");
    let model = ModelId::new("m");
    let index = IndexId::new("i");
    assert_eq!(
        GpuError::UnknownModel(model.clone()).to_string(),
        format!("Modell {model:?} nicht registriert")
    );
    assert_eq!(
        GpuError::UnknownIndex(index.clone()).to_string(),
        format!("Index {index:?} nicht angebunden")
    );
    assert_eq!(
        GpuError::AlreadyAttached(index.clone()).to_string(),
        format!("Index {index:?} bereits angebunden")
    );
    assert_eq!(
        GpuError::AlreadyRegistered(model.clone()).to_string(),
        format!("Modell {model:?} bereits registriert")
    );
}
