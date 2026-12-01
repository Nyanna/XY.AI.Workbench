use crate::d::staging_error::StagingError;

#[derive(Debug)]
pub(crate) enum PackError {
    Exhausted,
    Staging(StagingError),
}
