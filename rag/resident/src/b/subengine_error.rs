use crate::a::kernel_error::KernelError;
use crate::a::lane_kind::LaneKind;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use thiserror::Error;
use thiserror::__private21::AsDisplay;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum SubengineError {
    #[error("ungültige Subengine-Konfiguration: {0}")]
    InvalidConfig(String),
    #[error("Lane {kind:?} nicht erstellbar: {reason}")]
    LaneCreation { kind: LaneKind, reason: String },
    #[error("GPU-Lane {kind:?} ohne Stream (Default-Stream ist verboten)")]
    LaneWithoutStream { kind: LaneKind },
    #[error("Subengine nicht aktiviert")]
    NotActive,
    #[error("kein Compute-Pfad für {kind:?}")]
    NoPath { kind: ResourceKind },
    #[error("Lane {0:?} nicht vorhanden")]
    UnknownLane(LaneKind),
    #[error("{0}")]
    Kernel(KernelError),
    #[error("Ressource passt nicht zur Subengine: {0}")]
    Incompatible(String),
}

#[cfg(test)]
#[path = "test/subengine_error.rs"]
mod tests;
