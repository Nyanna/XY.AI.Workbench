use crate::b::format_error::FormatError;
use crate::a::mismatch::Mismatch;
use std::fmt;
use std::result::Result::Ok;
use crate::b::format_error::FormatError::ColumnSchemaMismatch;
use crate::b::format_error::FormatError::SchemaIncompatible;
use crate::b::format_error::FormatError::TokenizerDefinition;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for FormatError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            SchemaIncompatible { mismatches } => {
                write!(f, "Indexdatei nicht kompatibel:")?;
                for m in mismatches {
                    write!(
                        f, " [{}: erwartet '{}', gefunden '{}']", m.key, m.expected, m
                        .found
                    )?;
                }
                Ok(())
            }
            ColumnSchemaMismatch { expected, found } => {
                write!(
                    f,
                    "Spalten-Schema weicht ab: erwartet [{expected}], gefunden [{found}]"
                )
            }
            TokenizerDefinition(msg) => {
                write!(f, "Tokenizer-Definition nicht serialisierbar: {msg}")
            }
        }
    }
}
