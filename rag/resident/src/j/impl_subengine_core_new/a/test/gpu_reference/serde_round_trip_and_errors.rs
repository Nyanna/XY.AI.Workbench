use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::j::impl_subengine_core_new::a::gpu_reference::gpu_reference;
use crate::j::impl_subengine_core_new::a::gpu_reference::tests::n_::n;
use serde_json::from_str;
use serde_json::to_string as serde_json_to_string;
use std::string::ToString;

#[test]
fn serde_round_trip_and_errors() {
    let s = gpu_reference();
    let json = serde_json_to_string(&s).unwrap();
    assert_eq!(from_str::<CapabilitySet>(&json).unwrap(), s);

    let merged: CapabilitySet = from_str(r#"{"a":["1","1"]}"#).unwrap();
    assert_eq!(merged.values(&n("a")).unwrap().len(), 1);

    let err = from_str::<CapabilitySet>(r#"{"a":[]}"#).unwrap_err();
    assert!(err.to_string().contains("empty value set"));
}
