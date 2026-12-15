use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::c::combination::Combination;
use crate::a::fingerprint::Fingerprint;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::f::save_record::a::encode_record::b::encode_pairs::encode_pairs;
use crate::f::save_record::a::encode_record::a::escape::escape;
use std::convert::From;
use std::string::String;

pub(crate) fn encode_record(r: &CalibrationRecord) -> String {
    let fp = &r.fingerprint;
    let mut out = String::from("# kalibrierung\n");
    out.push_str(&format!("schema_version={}\n", fp.schema_version));
    for (key, value) in [
        ("subengine", &fp.subengine),
        ("gpu_name", &fp.gpu_name),
        ("compute_capability", &fp.compute_capability),
        ("driver_version", &fp.driver_version),
        ("cpu_features", &fp.cpu_features),
        ("model_id", &fp.model_id),
        ("engine_version", &fp.engine_version),
        ("execution", &fp.execution),
        ("model_revision", &fp.model_revision),
    ] {
        out.push_str(&format!("{key}={}\n", escape(value)));
    }
    out.push_str(&format!("unstable={}\n", r.unstable));
    for p in &r.profiles {
        out.push_str(
            &format!("profile={}|{}\n", p.position.fraction(), encode_pairs(& p.config)),
        );
    }
    push_annotated(&mut out, "discarded", &r.discarded);
    push_annotated(&mut out, "pruned", &r.pruned);
    out
}

pub(crate) fn push_annotated(out: &mut String, key: &str, items: &[Annotated]) {
    for a in items {
        out.push_str(
            &format!(
                "{key}={}|{}\n", encode_pairs(a.combination.values()), escape(& a.reason)
            ),
        );
    }
}
