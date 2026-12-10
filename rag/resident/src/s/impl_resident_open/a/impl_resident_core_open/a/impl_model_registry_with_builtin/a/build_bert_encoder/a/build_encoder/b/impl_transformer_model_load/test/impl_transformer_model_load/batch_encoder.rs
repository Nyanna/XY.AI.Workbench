use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
use crate::d::tensor_ref::TensorRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_encoder::tensorEncoder;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn batchEncoder(ids: &[u32], mask: &[u32], rows: usize, seq: usize) -> TensorRef {
    let t = tensorEncoder(&[2, rows, seq], DType::U32);
    let bytes: Vec<u8> = ids.iter().chain(mask).flat_map(|v| v.to_le_bytes()).collect();
    if !bytes.is_empty() {
        t.region().write(0, &bytes).unwrap();
    }
    t
}
