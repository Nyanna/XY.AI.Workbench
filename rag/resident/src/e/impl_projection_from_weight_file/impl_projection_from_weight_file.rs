use crate::a::entry_projection::EntryProjection;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::c::weight_file::WeightFile;
use crate::c::build_projection::build_projection::buildProjection;
use crate::e::impl_projection_from_weight_file::a::fetch_from_file::fetch_from_file::fetch_from_file;
use std::result::Result;

impl Projection {
    pub(crate) fn from_weight_file(
        file: &WeightFile,
        layer: &ProjectionLayer,
        input_dim: usize,
        output_dim: usize,
    ) -> Result<Projection, ProjectionError> {
        let fetch = |name: &str| fetch_from_file(file, name);
        buildProjection(&fetch, layer, input_dim, output_dim).map_err(|e| e.with_path(file.path()))
    }
}
