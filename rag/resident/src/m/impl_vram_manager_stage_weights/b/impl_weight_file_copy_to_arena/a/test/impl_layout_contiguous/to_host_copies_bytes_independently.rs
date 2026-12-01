use crate::a::access_error::AccessError;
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
use std::option::Option::None;
use std::vec::Vec;

#[test]
fn to_host_copies_bytes_independently() {
    let b = CountingMaterialization::new((0..16).collect(), false);
    let src = deviceMaterialization(&b, Layout::contiguous(&[2, 2], DType::F32));
    let m = materialize(Materialization::ToHost, src.clone()).unwrap();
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
