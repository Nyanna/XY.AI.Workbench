use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::fingerprint::Fingerprint;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::b::decode_pairs::decode_pairs;
use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::a::unescape::unescape;
use std::cmp::PartialEq;
use std::default::Default;
use std::iter::Extend;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;
pub(crate) fn decode_record(text: &str) -> Option<CalibrationRecord> {
    let mut record = CalibrationRecord {
        fingerprint: Fingerprint::default(),
        profiles: Vec::new(),
        unstable: false,
        discarded: Vec::new(),
        pruned: Vec::new(),
    };
    let mut known = false;
    for line in text.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let fp = &mut record.fingerprint;
        match key.trim() {
            "schema_version" => {
                fp.schema_version = unescape(value).trim().parse().unwrap_or(0);
            }
            "subengine" => fp.subengine = unescape(value),
            "gpu_name" => fp.gpu_name = unescape(value),
            "compute_capability" => fp.compute_capability = unescape(value),
            "driver_version" => fp.driver_version = unescape(value),
            "cpu_features" => fp.cpu_features = unescape(value),
            "model_id" => fp.model_id = unescape(value),
            "engine_version" => fp.engine_version = unescape(value),
            "execution" => fp.execution = unescape(value),
            "model_revision" => fp.model_revision = unescape(value),
            "unstable" => record.unstable = unescape(value).trim() == "true",
            "profile" => record.profiles.extend(decode_profile(value)),
            "discarded" => record.discarded.extend(decode_annotated(value)),
            "pruned" => record.pruned.extend(decode_annotated(value)),
            _ => continue,
        }
        known = true;
    }
    if !known {
        return None;
    }
    record.profiles.sort_by_key(|p| p.position);
    Some(record)
}
pub(crate) fn decode_annotated(v: &str) -> Option<Annotated> {
    let (comb, reason) = v.split_once('|')?;
    Some(Annotated {
        combination: Combination::from_values(decode_pairs(comb)?).ok()?,
        reason: unescape(reason),
    })
}
pub(crate) fn decode_profile(v: &str) -> Option<PrecisionProfile> {
    let (pos, cfg) = v.split_once('|')?;
    let position = Precision::from_fraction(pos.trim().parse().ok()?)?;
    Some(PrecisionProfile {
        position,
        config: decode_pairs(cfg)?,
    })
}
#[cfg(test)]
#[path = "test/decode_record.rs"]
mod tests;
