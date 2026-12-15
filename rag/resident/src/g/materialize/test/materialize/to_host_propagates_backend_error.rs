use crate::a::access_error::AccessError;
use crate::g::materialize::materialize::tests::counting_materialization::CountingMaterialization;
use crate::a::d_type::DTypeD;
use crate::e::device_result::DeviceResult;
use crate::b::layout::LayoutLayout;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use crate::g::materialize::materialize::tests::device_materialization::deviceMaterialization;
use crate::g::materialize::materialize::materialize;
use std::convert::Into;
use std::string::ToString;
use crate::g::materialize::a::materialization::Materialization::ToHost;

#[test]
fn to_host_propagates_backend_error() {
    let b = CountingMaterialization::new(vec![0; 8], true);
    let src = deviceMaterialization(&b, LayoutLayout::contiguous(&[2], DTypeD::F32));
    let e = materialize(ToHost, src).unwrap_err();
    assert_eq!(e, MaterializeError::Access(AccessError::Backend("boom".into())));
    assert!(! e.to_string().is_empty());
}
