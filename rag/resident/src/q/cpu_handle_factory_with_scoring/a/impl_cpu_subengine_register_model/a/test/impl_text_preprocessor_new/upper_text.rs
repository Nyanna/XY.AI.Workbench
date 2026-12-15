use crate::b::normalization_params::NormalizationParams;
use std::sync::atomic::AtomicUsize;

pub(crate) struct UpperText {
    pub(crate) steps: NormalizationParams,
    pub(crate) calls: AtomicUsize,
}
