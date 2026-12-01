#[derive(Debug)]
pub(crate) enum PoolError {
    /// Thread creation failed.
    Spawn(std::io::Error),
    /// The pool has been shut down; no new jobs are accepted.
    ShutDown,
}
