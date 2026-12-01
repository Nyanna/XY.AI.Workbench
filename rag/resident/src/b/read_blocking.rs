use crate::a::blocking_error::BlockingError;
use std::marker::Send;
use std::ops::FnOnce;
use std::result::Result;

/// Read without advice: runs `f` in the blocking pool.
pub(crate) async fn read_blocking<T, F>(f: F) -> Result<T, BlockingError>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| {
            if e.is_panic() { BlockingError::Panicked } else { BlockingError::Cancelled }
        })
}

#[cfg(test)]
#[path = "test/read_blocking.rs"]
mod tests;
