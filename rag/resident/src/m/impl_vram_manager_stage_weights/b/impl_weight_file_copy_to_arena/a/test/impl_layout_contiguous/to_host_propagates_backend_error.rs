use crate::a::access_error::AccessError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::counting_materialization::CountingMaterialization;
use crate::a::d_type::DType;
use crate::e::device_result::DeviceResult;
use crate::b::layout::Layout;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::device_materialization::deviceMaterialization;
use crate::g::materialize::materialize::materialize;
use std::convert::Into;
use std::string::ToString;

#[test]
fn to_host_propagates_backend_error() {
    let b = CountingMaterialization::new(vec![0; 8], true);
    let src = deviceMaterialization(&b, Layout::contiguous(&[2], DType::F32));
    let e = materialize(Materialization::ToHost, src).unwrap_err();
    assert_eq!(e, MaterializeError::Access(AccessError::Backend("boom".into())));
    assert!(! e.to_string().is_empty());
}
