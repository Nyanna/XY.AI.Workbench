use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::a::fingerprint::Fingerprint;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::cfg_calibration::cfgCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::fingerprint_calibration::fingerprintCalibration;

pub(crate) fn recordCalibration(engine: &str) -> CalibrationRecord {
    CalibrationRecord {
        fingerprint: fingerprintCalibration(engine),
        profiles: vec![
            PrecisionProfile { position : Precision::FASTEST, config : cfgCalibration(&
            [("batch_size", "8")]), }, PrecisionProfile { position :
            Precision::MOST_PRECISE, config : cfgCalibration(& [("batch_size", "1")]), },
        ],
        unstable: false,
        discarded: vec![],
        pruned: vec![],
    }
}
