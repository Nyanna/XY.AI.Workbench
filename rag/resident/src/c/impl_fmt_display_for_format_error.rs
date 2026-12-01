use crate::b::format_error::FormatError;
use crate::a::mismatch::Mismatch;
use std::fmt;
use std::result::Result::Ok;

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::SchemaIncompatible { mismatches } => {
                write!(f, "Indexdatei nicht kompatibel:")?;
                for m in mismatches {
                    write!(
                        f, " [{}: erwartet '{}', gefunden '{}']", m.key, m.expected, m
                        .found
                    )?;
                }
                Ok(())
            }
            FormatError::ColumnSchemaMismatch { expected, found } => {
                write!(
                    f,
                    "Spalten-Schema weicht ab: erwartet [{expected}], gefunden [{found}]"
                )
            }
            FormatError::TokenizerDefinition(msg) => {
                write!(f, "Tokenizer-Definition nicht serialisierbar: {msg}")
            }
        }
    }
}
