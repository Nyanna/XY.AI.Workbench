use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

/// Registers one encoder of `model` per compute dtype on `sub`, in the order of `dtypes`: the
/// first under `model`, every other one under `<model>@<dtype>`. Empty `dtypes`: the compute
/// dtype of the device. Only F32 and F16 are accepted.
pub(crate) fn register_gpu_encoders(
    sub: &GpuSubengine,
    model: &ModelId,
    descriptor: &ModelDescriptor,
    dtypes: &[DTypeD],
) -> Result<Vec<(DTypeD, ModelId)>, String> {
    let wanted = if dtypes.is_empty() { vec![sub.compute_dtype()] } else { dtypes.to_vec() };
    let mut encoders: Vec<(DTypeD, ModelId)> = Vec::with_capacity(wanted.len());
    for dtype in wanted {
        if !matches!(dtype, DTypeD::F32 | DTypeD::F16) {
            return Err(format!("the GPU encoder does not compute in {dtype:?}"));
        }
        if encoders.iter().any(|(known, _)| *known == dtype) {
            continue;
        }
        let id = if encoders.is_empty() {
            model.clone()
        } else {
            ModelId(format!("{model}@{dtype:?}"))
        };
        let mut own = descriptor.clone();
        own.compute_dtypes.gpu = dtype;
        sub.register_model(id.clone(), Arc::new(own))
            .map_err(|e| format!("encoder {id}: {e:?}"))?;
        encoders.push((dtype, id));
    }
    Ok(encoders)
}
