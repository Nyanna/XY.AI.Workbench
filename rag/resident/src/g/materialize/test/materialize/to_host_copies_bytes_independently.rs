use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::g::materialize::materialize::tests::counting_materialization::CountingMaterialization;
use crate::a::d_type::DTypeD;
use crate::e::device_result::DeviceResult;
use crate::b::layout::LayoutLayout;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use crate::g::materialize::materialize::tests::device_materialization::deviceMaterialization;
use crate::g::materialize::materialize::materialize;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::vec::Vec;
use crate::g::materialize::a::materialization::Materialization::ToHost;

#[test]
fn to_host_copies_bytes_independently() {
    let b = CountingMaterialization::new((0..16).collect(), false);
    let src = deviceMaterialization(&b, LayoutLayout::contiguous(&[2, 2], DTypeD::F32));
    let m = materialize(ToHost, src.clone()).unwrap();
    assert!(m.is_host());
    assert_eq!(m.handle(), None);
    let t = m.tensor();
    assert_eq!(t.offset_bytes(), 0);
    assert_eq!(t.layout(), src.tensor().layout());
    assert_eq!(t.region().len(), 16);
    assert!(! t.region().same_region(src.tensor().region()));
    src.tensor().region().write(0, &[99]).unwrap();
    let mut out = [0u8; 16];
    t.region().read(0, &mut out).unwrap();
    assert_eq!(out.to_vec(), (0..16).collect::< Vec < u8 >> ());
}
