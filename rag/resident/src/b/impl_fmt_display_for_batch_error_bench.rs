use crate::a::batch_error_bench::BatchErrorBench;
use std::fmt;

impl fmt::Display for BatchErrorBench {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BatchErrorBench::NotNumeric { value } => {
                write!(f, "batch size {value:?} is not a decimal number")
            }
            BatchErrorBench::Zero => write!(f, "batch size must not be zero"),
            BatchErrorBench::TooLarge { value, max } => {
                write!(f, "batch size {value} exceeds the maximum of {max}")
            }
            BatchErrorBench::Ambiguous { count } => {
                write!(f, "batch size axis carries {count} values, expected one")
            }
        }
    }
}
