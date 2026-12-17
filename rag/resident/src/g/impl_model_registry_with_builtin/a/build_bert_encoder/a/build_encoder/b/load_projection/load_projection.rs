use crate::a::encoder_build_error::EncoderBuildError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::multi_vector_config::MultiVectorConfig;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::incompatible_encoder::incompatibleEncoder;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::load_error_encoder::load_errorEncoder;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::load_projection::a::map_projection_error::map_projection_error;
use crate::a::encoder_build_error::EncoderBuildError::WeightNameMismatch;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;

pub(crate) fn load_projection(
    desc: &ModelDescriptor,
    layer: &ProjectionLayer,
    model_dim: usize,
) -> Result<Projection, EncoderBuildError> {
    let path = desc
        .weight_paths
        .first()
        .ok_or_else(|| load_errorEncoder("keine Gewichtsdateien"))?;
    let file = WeightFile::open(path).map_err(|e| load_errorEncoder(e.to_string()))?;
    let info = file
        .info(&layer.tensor_name)
        .ok_or_else(|| {
            WeightNameMismatch {
                name: layer.tensor_name.clone(),
            }
        })?;
    let (output, input) = match info.shape.as_slice() {
        [output, input] => (*output, *input),
        other => {
            return Err(
                incompatibleEncoder(
                    format!(
                        "Projection-Gewicht {} hat Rank {}, erwartet 2 ([output, input])",
                        layer.tensor_name, other.len()
                    ),
                ),
            );
        }
    };
    if input != model_dim {
        return Err(
            incompatibleEncoder(
                format!(
                    "Projection-Eingabe {input} inkompatibel zur Hauptmodell-Ausgabe {model_dim}"
                ),
            ),
        );
    }
    if let Some(mv) = &desc.multi_vector {
        if output != mv.dimension {
            return Err(
                incompatibleEncoder(
                    format!(
                        "Projection-Ausgabe {output} passt nicht zur Multi-Vector-Dimension {}",
                        mv.dimension
                    ),
                ),
            );
        }
    }
    Projection::from_weight_file(&file, layer, input, output)
        .map_err(map_projection_error)
}
