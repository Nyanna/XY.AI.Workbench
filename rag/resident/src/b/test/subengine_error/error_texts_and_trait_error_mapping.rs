use crate::a::kernel_error::KernelError;
use crate::a::lane_kind::LaneKind;
use crate::b::subengine_error::SubengineError;
use std::clone::Clone;
use std::string::ToString;
use crate::a::kernel_error::KernelError::UnknownKernel;

#[test]
fn error_texts_and_trait_error_mapping() {
    assert_eq!(
        SubengineError::InvalidConfig("x".to_string()).to_string(),
        "ungültige Subengine-Konfiguration: x"
    );
    assert_eq!(
        SubengineError::LaneCreation { kind : LaneKind::Update, reason : "r".to_string()
        } .to_string(), "Lane Update nicht erstellbar: r"
    );
    assert_eq!(
        SubengineError::LaneWithoutStream { kind : LaneKind::CopyD2H } .to_string(),
        "GPU-Lane CopyD2H ohne Stream (Default-Stream ist verboten)"
    );
    assert_eq!(SubengineError::NotActive.to_string(), "Subengine nicht aktiviert");
    assert_eq!(
        SubengineError::UnknownLane(LaneKind::Query).to_string(),
        "Lane Query nicht vorhanden"
    );
    let inner = UnknownKernel("k".to_string());
    assert_eq!(SubengineError::Kernel(inner.clone()).to_string(), inner.to_string());
    assert_eq!(
        SubengineError::Incompatible("y".to_string()).to_string(),
        "Ressource passt nicht zur Subengine: y"
    );
}
