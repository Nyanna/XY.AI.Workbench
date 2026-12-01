use crate::c::combination::Combination;
use crate::d::front_point::FrontPoint;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
use std::time::Duration;
use std::vec::Vec;

pub(crate) fn front() -> Vec<FrontPoint> {
    vec![
        FrontPoint { combination : comb(& [("batch_size", "8")]), time :
        Duration::from_micros(100), deviation : 0.05, }, FrontPoint { combination :
        comb(& [("batch_size", "1")]), time : Duration::from_micros(400), deviation :
        0.0, },
    ]
}
