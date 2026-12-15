use crate::c::access_region::AccessRegion;
use crate::g::materialize::materialize::tests::counting_materialization::CountingMaterialization;
use crate::a::d_type::DTypeD;
use crate::e::device_result::DeviceResult;
use crate::b::layout::LayoutLayout;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use crate::d::tensor_ref::TensorRef;
use crate::g::materialize::materialize::tests::device_materialization::deviceMaterialization;
use crate::g::materialize::materialize::materialize;
use std::sync::atomic::Ordering;
use crate::g::materialize::a::materialization::Materialization::ToHost;

#[test]
fn to_host_empty_does_not_read() {
    let b = CountingMaterialization::new(vec![0; 8], false);
    let src = deviceMaterialization(&b, LayoutLayout::contiguous(&[0], DTypeD::F32));
    let m = materialize(ToHost, src).unwrap();
    assert_eq!(m.tensor().region().len(), 0);
    assert_eq!(b.reads.load(Ordering::SeqCst), 0);
}
