use crate::a::blocking_error::BlockingError::Cancelled;
use crate::a::blocking_error::BlockingError::Panicked;
use tokio::task::spawn_blocking;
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
    spawn_blocking(f)
        .await
        .map_err(|e| {
            if e.is_panic() { Panicked } else { Cancelled }
        })
}

#[cfg(test)]
#[path = "test/read_blocking.rs"]
mod tests;
