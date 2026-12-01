use crate::e::loaded_weights::LoadedWeights;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn weight_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<WeightFile>();
    check::<WeightInfo>();
    check::<LoadedWeights>();
    check::<WeightError>();
}
