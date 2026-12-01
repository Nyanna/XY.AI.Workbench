use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::counting_materialization::CountingMaterialization;
use crate::a::d_type::DType;
use crate::e::device_result::DeviceResult;
use crate::b::layout::Layout;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use crate::d::tensor_ref::TensorRef;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::device_materialization::deviceMaterialization;
use crate::g::materialize::materialize::materialize;
use std::sync::atomic::Ordering;

#[test]
fn to_host_empty_does_not_read() {
    let b = CountingMaterialization::new(vec![0; 8], false);
    let src = deviceMaterialization(&b, Layout::contiguous(&[0], DType::F32));
    let m = materialize(Materialization::ToHost, src).unwrap();
    assert_eq!(m.tensor().region().len(), 0);
    assert_eq!(b.reads.load(Ordering::SeqCst), 0);
}
