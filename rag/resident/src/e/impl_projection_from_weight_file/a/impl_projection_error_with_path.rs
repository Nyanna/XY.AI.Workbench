use crate::a::projection_error::ProjectionError;
use std::option::Option::None;
use std::option::Option::Some;
use std::path::Path;
use crate::a::projection_error::ProjectionError::Load;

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
