use crate::a::report_error::ReportError;
use std::fmt;

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReportError::MissingSearchParams => {
                f.write_str("similarity search parameters are missing")
            }
        }
    }
}
