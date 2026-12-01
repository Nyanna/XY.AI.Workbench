use thiserror::Error;

#[derive(Debug, thiserror::Error)]
pub(crate) enum BlockingError {
    #[error("blocking task was cancelled")]
    Cancelled,
    #[error("blocking task panicked")]
    Panicked,
}
