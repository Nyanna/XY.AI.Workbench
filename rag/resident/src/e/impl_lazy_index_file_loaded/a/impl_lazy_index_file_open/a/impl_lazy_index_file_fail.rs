use crate::a::open_error::OpenError::Unavailable;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use std::clone::Clone;
use std::convert::Into;
use std::string::String;
use tracing::error;

impl LazyIndexFile {
    pub(crate) fn fail(&self, cause: impl Into<String>) -> OpenError {
        let cause = cause.into();
        error!(path = % self.path.display(), cause = % cause, "index open failed");
        Unavailable {
            path: self.path.clone(),
            cause,
        }
    }
}
