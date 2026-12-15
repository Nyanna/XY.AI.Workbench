use crate::a::d_type::DTypeD;
use crate::a::entry_projection::EntryProjection;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use crate::c::build_projection::build_projection::buildProjection;
use crate::b::load_error_projection::load_errorProjection;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::a::projection_error::ProjectionError::WeightNameMismatch;
use crate::c::weight_error::WeightError::NotFound;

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

pub(crate) fn fetch_from_file<'a>(
    file: &'a WeightFile,
    name: &str,
) -> Result<Option<EntryProjection<'a>>, ProjectionError> {
    let Some(info) = file.info(name) else {
        return Ok(None);
    };
    let bytes = file
        .raw_bytes(name)
        .map_err(|e| match e {
            NotFound { name } => {
                WeightNameMismatch {
                    name,
                }
            }
            other => load_errorProjection(other.to_string()),
        })?;
    Ok(
        Some(EntryProjection {
            dtype: info.dtype.to_safetensors(),
            shape: info.shape.clone(),
            bytes,
        }),
    )
}
