use crate::a::batch_error_bench::BatchErrorBench;
use std::fmt;
use crate::a::batch_error_bench::BatchErrorBench::Ambiguous;
use crate::a::batch_error_bench::BatchErrorBench::NotNumeric;
use crate::a::batch_error_bench::BatchErrorBench::TooLarge;
use crate::a::batch_error_bench::BatchErrorBench::Zero;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for BatchErrorBench {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NotNumeric { value } => {
                write!(f, "batch size {value:?} is not a decimal number")
            }
            Zero => write!(f, "batch size must not be zero"),
            TooLarge { value, max } => {
                write!(f, "batch size {value} exceeds the maximum of {max}")
            }
            Ambiguous { count } => {
                write!(f, "batch size axis carries {count} values, expected one")
            }
        }
    }
}
