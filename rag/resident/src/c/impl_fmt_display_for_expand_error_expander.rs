use crate::b::expand_error_expander::ExpandErrorExpander::Config;
use crate::b::expand_error_expander::ExpandErrorExpander::ForeignTaskKind;
use crate::b::expand_error_expander::ExpandErrorExpander::ScoringUnavailable;
use crate::b::expand_error_expander::ExpandErrorExpander::UnknownModel;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;
use std::fmt;

impl Display for ExpandErrorExpander {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ForeignTaskKind { expected, got } => {
                write!(f, "fremde Task-Art: erwartet {expected}, erhalten {got}")
            }
            UnknownModel { model } => {
                write!(f, "unbekanntes Modell: {model}")
            }
            Config(e) => write!(f, "Konfigurationsfehler: {e}"),
            ScoringUnavailable { scorer } => {
                write!(f, "Scoring-Verfahren nicht verfügbar: {scorer}")
            }
        }
    }
}
