use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::region_encoder::regionEncoder;

pub(crate) fn tensorEncoder(shape: &[usize], dtype: DTypeD) -> TensorRef {
    let layout = LayoutLayout::contiguous(shape, dtype);
    TensorRef::new(regionEncoder(layout.byte_len()), layout).unwrap()
}
