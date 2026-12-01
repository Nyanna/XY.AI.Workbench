use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;

pub(crate) fn comboCpu(batch: &str) -> Combination {
    Combination::new().with(crate::c::batch_size_capability::batch_sizeCapability(), batch).unwrap()
}
