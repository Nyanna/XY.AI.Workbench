use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::a::projection_error::ProjectionError::Load;
use std::option::Option::Some;
use std::path::Path;
use std::result::Result;
use std::string::ToString;

impl Projection {
    pub(crate) fn from_file(
        path: &Path,
        layer: &ProjectionLayer,
        input_dim: usize,
        output_dim: usize,
    ) -> Result<Projection, ProjectionError> {
        let file = WeightFile::open(path)
            .map_err(|e| Load {
                path: Some(path.to_path_buf()),
                reason: e.to_string(),
            })?;
        Projection::from_weight_file(&file, layer, input_dim, output_dim)
    }
}
