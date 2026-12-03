use crate::a::d_type::DType;
use crate::c::combination::Combination;
use crate::c::precision_profile::PrecisionProfile;
use crate::j::impl_measure_for_gpu_measurer::a::gpu_dtype::gpu_dtype;
use std::option::Option;
use std::result::Result::Ok;

/// Dtype the documents are scored in under `profile`; `None` if the profile asks for one the
/// GPU scorer does not support.
pub(crate) fn document_dtype(profile: &PrecisionProfile) -> Option<DType> {
    let combination = Combination {
        values: profile.config.clone(),
        seq_lens: Vec::new(),
    };
    gpu_dtype(&combination).ok()
}
