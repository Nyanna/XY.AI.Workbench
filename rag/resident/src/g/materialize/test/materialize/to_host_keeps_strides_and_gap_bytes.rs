use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::g::materialize::materialize::tests::counting_materialization::CountingMaterialization;
use crate::a::d_type::DTypeD;
use crate::e::device_result::DeviceResult;
use crate::b::layout::LayoutLayout;
use crate::a::layout_error::LayoutError;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use crate::d::tensor_ref::TensorRef;
use crate::g::materialize::materialize::tests::device_materialization::deviceMaterialization;
use crate::g::materialize::materialize::materialize;
use std::clone::Clone;
use std::iter::Iterator;
use std::vec::Vec;
use crate::g::materialize::a::materialization::Materialization::ToHost;

#[test]
fn to_host_keeps_strides_and_gap_bytes() {
    let b = CountingMaterialization::new((0..32).collect(), false);
    let layout = LayoutLayout::new(vec![2, 2], vec![12, 4], DTypeD::F32).unwrap();
    let src = deviceMaterialization(&b, layout.clone());
    let m = materialize(ToHost, src).unwrap();
    let t = m.tensor();
    assert_eq!(t.layout(), & layout);
    assert_eq!(t.region().len(), 12 + 4 + 4);
    let mut out = vec![0u8; 20];
    t.region().read(0, &mut out).unwrap();
    assert_eq!(out, (0..20).collect::< Vec < u8 >> ());
}
