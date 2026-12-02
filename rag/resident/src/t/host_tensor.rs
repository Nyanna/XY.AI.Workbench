use crate::a::d_type::DType;
use crate::a::host_buffer::HostBuffer;
use crate::b::layout::Layout;
use crate::c::access_region::AccessRegion;
use crate::d::tensor_ref::TensorRef;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

/// Contiguous host tensor over `bytes`.
pub(crate) fn host_tensor(bytes: Vec<u8>, shape: &[usize], dtype: DType) -> Result<TensorRef, String> {
    let layout = Layout::contiguous(shape, dtype);
    TensorRef::new(AccessRegion::new(Arc::new(HostBuffer::new(bytes))), layout)
        .map_err(|e| format!("host tensor {shape:?}: {e:?}"))
}
