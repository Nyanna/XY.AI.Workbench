use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::b::tensor_ref_error::TensorRefError::ExceedsRegion;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl TensorRef {
    pub(crate) fn with_offset(
        region: AccessRegion,
        layout: LayoutLayout,
        offset_bytes: usize,
    ) -> Result<TensorRef, TensorRefError> {
        let region_len = region.len();
        let end_bytes = span_bytes(&layout)
            .and_then(|span| offset_bytes.checked_add(span))
            .ok_or(ExceedsRegion {
                required_end: usize::MAX,
                region_len,
            })?;
        if end_bytes > region_len {
            return Err(ExceedsRegion {
                required_end: end_bytes,
                region_len,
            });
        }
        Ok(TensorRef {
            region,
            layout,
            offset_bytes,
            end_bytes,
        })
    }
}

/// Bytes spanned from the origin to the end of the last element; `None` on overflow.
pub(crate) fn span_bytes(layout: &LayoutLayout) -> Option<usize> {
    if layout.shape().iter().any(|&d| d == 0) {
        return Some(0);
    }
    let mut span = layout.dtype().size_in_bytes();
    for (&d, &s) in layout.shape().iter().zip(layout.strides()) {
        span = span.checked_add((d - 1).checked_mul(s)?)?;
    }
    Some(span)
}
