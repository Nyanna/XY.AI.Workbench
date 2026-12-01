use crate::c::cpu_error::CpuError;
use crate::a::encoder_error::EncoderError;
use crate::a::index_id::IndexId;
use crate::a::kernel_error::KernelError;
use crate::a::lane_set_error::LaneSetError;
use crate::a::model_id::ModelId;
use crate::a::pool_error::PoolError;
use crate::b::subengine_error::SubengineError;
use std::fmt;

impl fmt::Display for CpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CpuError::InvalidConfig(m) => {
                write!(f, "ungültige CPU-Subengine-Konfiguration: {m}")
            }
            CpuError::Subengine(e) => write!(f, "{e}"),
            CpuError::UnknownModel(m) => write!(f, "Modell {m} nicht registriert"),
            CpuError::UnknownIndex(i) => write!(f, "Index {i} nicht angebunden"),
            CpuError::AlreadyAttached(i) => write!(f, "Index {i} bereits angebunden"),
            CpuError::AlreadyRegistered(m) => write!(f, "Modell {m} bereits registriert"),
            CpuError::Load(m) => write!(f, "Laden fehlgeschlagen: {m}"),
            CpuError::Backoff { .. } => write!(f, "Ressource im Backoff"),
            CpuError::Unavailable(k) => write!(f, "Ressource nicht verfügbar: {k}"),
            CpuError::Encoder(e) => write!(f, "{e}"),
            CpuError::Normalize(m) => write!(f, "Normalisierung fehlgeschlagen: {m}"),
            CpuError::IndexOpen(m) => write!(f, "Index öffnen fehlgeschlagen: {m}"),
            CpuError::Kernel(e) => write!(f, "{e}"),
            CpuError::QueryDimMismatch { query, row_bytes } => {
                write!(
                    f, "Query-Dimension {query} passt nicht zu Vektorgröße {row_bytes}"
                )
            }
            CpuError::Pool(e) => write!(f, "{e}"),
            CpuError::Lane(e) => write!(f, "{e}"),
        }
    }
}
