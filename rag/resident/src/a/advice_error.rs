use std::io::Error as IoError;
use thiserror::Error;
use thiserror::__private21::AsDisplay;

#[derive(Debug, thiserror::Error)]
pub(crate) enum AdviceError {
    #[error("range start {start} is behind end {end}")]
    StartAfterEnd { start: u64, end: u64 },
    #[error("range end {end} exceeds mapping length {len}")]
    EndBeyondLen { end: u64, len: u64 },
    #[error("os error: {0}")]
    Os(#[from] IoError),
}
