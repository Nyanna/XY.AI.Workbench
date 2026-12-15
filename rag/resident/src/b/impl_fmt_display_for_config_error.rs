use crate::a::config_error::ConfigError;
use std::fmt;
use crate::a::config_error::ConfigError::ZeroTopK;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ZeroTopK => f.write_str("top_k muss größer als 0 sein"),
        }
    }
}
