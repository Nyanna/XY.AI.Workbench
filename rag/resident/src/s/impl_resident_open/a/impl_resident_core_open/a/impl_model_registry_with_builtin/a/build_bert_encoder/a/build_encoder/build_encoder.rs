use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::a::encoder_error::EncoderError;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::multi_vector_config::MultiVectorConfig;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::incompatible_encoder::incompatibleEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::load_error_encoder::load_errorEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::resolve_normalization::resolve_normalization::resolve_normalization;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use crate::a::pooling::Pooling::Cls;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;
use crate::a::projection_error::ProjectionError::IncompatibleDType;
use crate::a::projection_error::ProjectionError::IncompatibleShape;
use crate::a::projection_error::ProjectionError::InputDimMismatch;
use crate::a::transformer_error::TransformerError::EncodingFailed;

pub(crate) fn build_encoder(
    desc: &ModelDescriptor,
    class: DeviceClass,
) -> Result<BuiltEncoder, EncoderBuildError> {
    desc.validate()
        .map_err(|e| match e {
            ModelConfigError::Incompatible { reason } => {
                EncoderBuildError::Incompatible {
                    reason,
                }
            }
        })?;
    let multi_vector = desc.multi_vector.is_some();
    let pooling = if multi_vector {
        PerToken
    } else {
        match desc.pooling {
            Mean | PerToken => desc.pooling,
            Cls => {
                return Err(incompatibleEncoder("Pooling Cls wird nicht unterstützt"));
            }
        }
    };
    if multi_vector && desc.projection_layers.is_empty() {
        return Err(incompatibleEncoder("Projection-Head fehlt"));
    }
    if desc.projection_layers.len() > 1 {
        return Err(
            incompatibleEncoder(
                format!(
                    "{} Projection-Layers angegeben, der Encoder unterstützt genau eine",
                    desc.projection_layers.len()
                ),
            ),
        );
    }
    if !desc.projection_layers.is_empty() && desc.weight_paths.is_empty() {
        return Err(load_errorEncoder("keine Gewichtsdateien"));
    }
    let model = Arc::new(TransformerModel::load(desc, class).map_err(map_model_error)?);
    let projection = match desc.projection_layers.first() {
        Some(layer) => Some(Arc::new(load_projection(desc, layer, model.dimension())?)),
        None => None,
    };
    let normalization = resolve_normalization(Some(desc.normalization));
    let encoder = Encoder::new(
            Arc::clone(&model),
            projection.clone(),
            pooling,
            normalization,
            desc.storage_dtype,
        )
        .map_err(|e| match e {
            EncoderError::Incompatible { .. } => incompatibleEncoder(e.to_string()),
            other => load_errorEncoder(other.to_string()),
        })?;
    Ok(BuiltEncoder {
        encoder,
        model,
        projection,
        device_class: class,
        compute_dtype: desc.compute_dtype(class),
        multi_vector,
    })
}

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
            EncoderBuildError::WeightNameMismatch {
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

pub(crate) fn map_model_error(e: TransformerError) -> EncoderBuildError {
    match e {
        TransformerError::Incompatible { reason } => {
            EncoderBuildError::Incompatible {
                reason,
            }
        }
        TransformerError::WeightNameMismatch { name } => {
            EncoderBuildError::WeightNameMismatch {
                name,
            }
        }
        TransformerError::Load { reason }
        | EncodingFailed { reason } => {
            EncoderBuildError::Load { reason }
        }
    }
}

pub(crate) fn map_projection_error(e: ProjectionError) -> EncoderBuildError {
    match e {
        ProjectionError::WeightNameMismatch { name } => {
            EncoderBuildError::WeightNameMismatch {
                name,
            }
        }
        IncompatibleShape { tensor, actual, expected } => {
            incompatibleEncoder(
                format!("Tensor {tensor} hat Shape {actual:?}, erwartet {expected:?}"),
            )
        }
        IncompatibleDType { tensor, dtype } => {
            incompatibleEncoder(format!("Tensor {tensor} hat nicht unterstützten Typ {dtype}"))
        }
        InputDimMismatch { expected, actual } => {
            incompatibleEncoder(
                format!("Projection-Eingabedimension {actual} statt {expected}"),
            )
        }
        ProjectionError::Load { path: Some(path), reason } => {
            load_errorEncoder(format!("{reason} ({})", path.display()))
        }
        ProjectionError::Load { path: None, reason } => load_errorEncoder(reason),
    }
}
