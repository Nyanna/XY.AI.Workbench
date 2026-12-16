use crate::a::report_error::ReportError::MissingSearchParams;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::report_error::ReportError;
use std::fmt;

impl Display for ReportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            MissingSearchParams => {
                f.write_str("similarity search parameters are missing")
            }
        }
    }
}
