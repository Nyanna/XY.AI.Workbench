use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::counting_materialization::CountingMaterialization;
use crate::a::d_type::DType;
use crate::e::device_result::DeviceResult;
use crate::b::layout::Layout;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::device_materialization::deviceMaterialization;
use crate::g::materialize::materialize::materialize;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn keep_on_device_does_not_touch_backend() {
    let b = CountingMaterialization::new((0..16).collect(), false);
    let r = deviceMaterialization(&b, Layout::contiguous(&[4], DType::F32));
    let m = materialize(Materialization::KeepOnDevice, r.clone()).unwrap();
    assert!(m.is_device() && ! m.is_host());
    assert_eq!(m.handle(), Some(r.handle()));
    assert!(m.tensor().region().same_region(r.tensor().region()));
    assert_eq!(b.reads.load(Ordering::SeqCst), 0);
}
