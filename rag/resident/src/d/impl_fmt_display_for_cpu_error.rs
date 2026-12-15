use crate::c::cpu_error::CpuError;
use crate::a::encoder_error::EncoderError;
use crate::a::index_id::IndexId;
use crate::a::kernel_error::KernelError;
use crate::a::lane_set_error::LaneSetError;
use crate::a::model_id::ModelId;
use crate::a::pool_error::PoolError;
use crate::b::subengine_error::SubengineError;
use std::fmt;
use crate::c::cpu_error::CpuError::AlreadyAttached;
use crate::c::cpu_error::CpuError::AlreadyRegistered;
use crate::c::cpu_error::CpuError::Backoff;
use crate::c::cpu_error::CpuError::Encoder;
use crate::c::cpu_error::CpuError::IndexOpen;
use crate::c::cpu_error::CpuError::InvalidConfig;
use crate::c::cpu_error::CpuError::Kernel;
use crate::c::cpu_error::CpuError::Lane;
use crate::c::cpu_error::CpuError::Load;
use crate::c::cpu_error::CpuError::Normalize;
use crate::c::cpu_error::CpuError::Pool;
use crate::c::cpu_error::CpuError::QueryDimMismatch;
use crate::c::cpu_error::CpuError::Subengine;
use crate::c::cpu_error::CpuError::Unavailable;
use crate::c::cpu_error::CpuError::UnknownIndex;
use crate::c::cpu_error::CpuError::UnknownModel;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for CpuError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidConfig(m) => {
                write!(f, "ungültige CPU-Subengine-Konfiguration: {m}")
            }
            Subengine(e) => write!(f, "{e}"),
            UnknownModel(m) => write!(f, "Modell {m} nicht registriert"),
            UnknownIndex(i) => write!(f, "Index {i} nicht angebunden"),
            AlreadyAttached(i) => write!(f, "Index {i} bereits angebunden"),
            AlreadyRegistered(m) => write!(f, "Modell {m} bereits registriert"),
            Load(m) => write!(f, "Laden fehlgeschlagen: {m}"),
            Backoff { .. } => write!(f, "Ressource im Backoff"),
            Unavailable(k) => write!(f, "Ressource nicht verfügbar: {k}"),
            Encoder(e) => write!(f, "{e}"),
            Normalize(m) => write!(f, "Normalisierung fehlgeschlagen: {m}"),
            IndexOpen(m) => write!(f, "Index öffnen fehlgeschlagen: {m}"),
            Kernel(e) => write!(f, "{e}"),
            QueryDimMismatch { query, row_bytes } => {
                write!(
                    f, "Query-Dimension {query} passt nicht zu Vektorgröße {row_bytes}"
                )
            }
            Pool(e) => write!(f, "{e}"),
            Lane(e) => write!(f, "{e}"),
        }
    }
}
