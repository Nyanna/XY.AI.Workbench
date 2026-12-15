use crate::b::engine_error::EngineError;
use crate::a::planner_config_error::PlannerConfigError;
use std::clone::Clone;
use std::string::ToString;
use crate::a::planner_config_error::PlannerConfigError::StartFailed;

#[test]
fn error_messagesEngine() {
    assert_eq!(
        EngineError::Config { field : "model" } .to_string(),
        "Konfigurationsfehler: Pflichtfeld 'model' fehlt"
    );
    assert_eq!(
        EngineError::DuplicateIndex("a".to_string()).to_string(),
        "Index-ID bereits registriert: a"
    );
    assert_eq!(
        EngineError::Subengine { name : "gpu".to_string(), reason : "boom".to_string(), }
        .to_string(), "Subengine 'gpu' konnte nicht erzeugt werden: boom"
    );
    assert_eq!(
        EngineError::Pool("x".to_string()).to_string(),
        "Worker-Pool konnte nicht gestartet werden: x"
    );
    assert_eq!(EngineError::ShutDown.to_string(), "Engine ist heruntergefahren");
    assert_eq!(
        EngineError::ShutdownFailed("y".to_string()).to_string(),
        "Shutdown fehlgeschlagen: y"
    );
    let inner = StartFailed {
        subengine: "e".to_string(),
        reason: "r".to_string(),
    };
    assert_eq!(EngineError::Planner(inner.clone()).to_string(), inner.to_string());
}
