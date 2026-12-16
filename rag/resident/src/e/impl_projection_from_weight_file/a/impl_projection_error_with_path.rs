use crate::a::projection_error::ProjectionError;
use crate::a::projection_error::ProjectionError::Load;
use std::option::Option::None;
use std::option::Option::Some;
use std::path::Path;

impl ProjectionError {
    pub(crate) fn with_path(self, path: &Path) -> ProjectionError {
        match self {
            Load { path: None, reason } => {
                Load {
                    path: Some(path.to_path_buf()),
                    reason,
                }
            }
            other => other,
        }
    }
}
