use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::d::tensor_ref::TensorRef;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::tensor_encoder::tensorEncoder;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn batchEncoder(ids: &[u32], mask: &[u32], rows: usize, seq: usize) -> TensorRef {
    let t = tensorEncoder(&[2, rows, seq], DTypeD::U32);
    let bytes: Vec<u8> = ids.iter().chain(mask).flat_map(|v| v.to_le_bytes()).collect();
    if !bytes.is_empty() {
        t.region().write(0, &bytes).unwrap();
    }
    t
}
