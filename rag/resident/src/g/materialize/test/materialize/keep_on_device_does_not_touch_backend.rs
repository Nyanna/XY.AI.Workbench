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
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use crate::g::materialize::a::materialization::Materialization::KeepOnDevice;

#[test]
fn keep_on_device_does_not_touch_backend() {
    let b = CountingMaterialization::new((0..16).collect(), false);
    let r = deviceMaterialization(&b, LayoutLayout::contiguous(&[4], DTypeD::F32));
    let m = materialize(KeepOnDevice, r.clone()).unwrap();
    assert!(m.is_device() && ! m.is_host());
    assert_eq!(m.handle(), Some(r.handle()));
    assert!(m.tensor().region().same_region(r.tensor().region()));
    assert_eq!(b.reads.load(Ordering::SeqCst), 0);
}
