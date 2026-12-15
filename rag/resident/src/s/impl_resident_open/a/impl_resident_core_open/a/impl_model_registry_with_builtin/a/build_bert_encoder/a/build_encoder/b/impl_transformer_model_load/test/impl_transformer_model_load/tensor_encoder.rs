use crate::c::access_region::AccessRegion;
use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::region_encoder::regionEncoder;

pub(crate) fn tensorEncoder(shape: &[usize], dtype: DTypeD) -> TensorRef {
    let layout = LayoutLayout::contiguous(shape, dtype);
    TensorRef::new(regionEncoder(layout.byte_len()), layout).unwrap()
}
