use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;
use std::fmt;

impl fmt::Display for ExpandErrorExpander {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExpandErrorExpander::ForeignTaskKind { expected, got } => {
                write!(f, "fremde Task-Art: erwartet {expected}, erhalten {got}")
            }
            ExpandErrorExpander::UnknownModel { model } => {
                write!(f, "unbekanntes Modell: {model}")
            }
            ExpandErrorExpander::Config(e) => write!(f, "Konfigurationsfehler: {e}"),
            ExpandErrorExpander::ScoringUnavailable { scorer } => {
                write!(f, "Scoring-Verfahren nicht verfügbar: {scorer}")
            }
        }
    }
}
