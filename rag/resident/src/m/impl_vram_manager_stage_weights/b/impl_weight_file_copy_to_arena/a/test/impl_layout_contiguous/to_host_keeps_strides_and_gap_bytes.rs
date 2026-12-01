use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::counting_materialization::CountingMaterialization;
use crate::a::d_type::DType;
use crate::e::device_result::DeviceResult;
use crate::b::layout::Layout;
use crate::a::layout_error::LayoutError;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use crate::d::tensor_ref::TensorRef;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::device_materialization::deviceMaterialization;
use crate::g::materialize::materialize::materialize;
use std::clone::Clone;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn to_host_keeps_strides_and_gap_bytes() {
    let b = CountingMaterialization::new((0..32).collect(), false);
    let layout = Layout::new(vec![2, 2], vec![12, 4], DType::F32).unwrap();
    let src = deviceMaterialization(&b, layout.clone());
    let m = materialize(Materialization::ToHost, src).unwrap();
    let t = m.tensor();
    assert_eq!(t.layout(), & layout);
    assert_eq!(t.region().len(), 12 + 4 + 4);
    let mut out = vec![0u8; 20];
    t.region().read(0, &mut out).unwrap();
    assert_eq!(out, (0..20).collect::< Vec < u8 >> ());
}
