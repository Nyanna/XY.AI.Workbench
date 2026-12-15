use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::b::transformer_model::TransformerModel;
use crate::b::incompatible_encoder_interface::incompatibleEncoderInterface;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl Encoder {
    pub(crate) fn new(
        model: Arc<TransformerModel>,
        projection: Option<Arc<Projection>>,
        pooling: Pooling,
        normalization: Normalization,
        storage_dtype: DTypeD,
    ) -> Result<Encoder, EncoderError> {
        if !matches!(storage_dtype, DTypeD::F32 | DTypeD::F16 | DTypeD::BF16) {
            return Err(
                incompatibleEncoderInterface(
                    "storage_dtype",
                    "F32, F16 or BF16",
                    storage_dtype.to_safetensors(),
                ),
            );
        }
        if let Some(p) = &projection {
            if p.input_dim() != model.dimension() {
                return Err(
                    incompatibleEncoderInterface(
                        "projection input_dim",
                        model.dimension().to_string(),
                        p.input_dim().to_string(),
                    ),
                );
            }
        }
        let dim = projection
            .as_ref()
            .map_or_else(|| model.dimension(), |p| p.output_dim());
        let pool_norm = PoolNorm::new(pooling, normalization, dim)
            .map_err(|e| incompatibleEncoderInterface("pooling", "non-zero dimension", e.to_string()))?;
        Ok(Encoder {
            model,
            projection,
            pooling,
            pool_norm,
            storage_dtype,
        })
    }
}
