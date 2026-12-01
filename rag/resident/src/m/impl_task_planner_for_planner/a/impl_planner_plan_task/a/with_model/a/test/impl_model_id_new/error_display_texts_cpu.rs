use crate::c::cpu_error::CpuError;
use crate::a::index_id::IndexId;
use crate::a::kernel_error::KernelError;
use crate::a::lane_set_error::LaneSetError;
use crate::a::model_id::ModelId;
use std::clone::Clone;
use std::convert::Into;
use std::string::ToString;
use std::time::Instant;

#[test]
fn error_display_textsCpu() {
    let id = IndexId::new("idx");
    let model = ModelId::new("m");
    assert_eq!(
        CpuError::InvalidConfig("x".into()).to_string(),
        "ungültige CPU-Subengine-Konfiguration: x"
    );
    assert_eq!(
        CpuError::UnknownModel(model.clone()).to_string(), "Modell m nicht registriert"
    );
    assert_eq!(
        CpuError::AlreadyRegistered(model).to_string(), "Modell m bereits registriert"
    );
    assert_eq!(
        CpuError::UnknownIndex(id.clone()).to_string(), "Index idx nicht angebunden"
    );
    assert_eq!(
        CpuError::AlreadyAttached(id).to_string(), "Index idx bereits angebunden"
    );
    assert_eq!(CpuError::Load("boom".into()).to_string(), "Laden fehlgeschlagen: boom");
    assert_eq!(
        CpuError::Backoff { until : Instant::now() } .to_string(), "Ressource im Backoff"
    );
    assert_eq!(
        CpuError::Unavailable("enc:m".into()).to_string(),
        "Ressource nicht verfügbar: enc:m"
    );
    assert_eq!(
        CpuError::IndexOpen("kaputt".into()).to_string(),
        "Index öffnen fehlgeschlagen: kaputt"
    );
    assert_eq!(
        CpuError::Kernel(KernelError::UnknownKernel("k".into())).to_string(),
        "unknown kernel: k"
    );
    assert_eq!(
        CpuError::QueryDimMismatch { query : 3, row_bytes : 16 } .to_string(),
        "Query-Dimension 3 passt nicht zu Vektorgröße 16"
    );
    assert!(
        std::error::Error::source(& CpuError::Lane(LaneSetError::NoLanes)).is_some()
    );
    assert!(std::error::Error::source(& CpuError::Load("x".into())).is_none());
}
