use crate::a::adapter_error::AdapterError;
use crate::a::bounds::Bounds;
use crate::a::d_type::DTypeD;
use crate::e::doc_segment::DocSegment;
use crate::b::geometry_max::GeometryMax;
use crate::a::lib_tensor::LibTensor;
use crate::c::max_sim_error::MaxSimError;
use crate::d::segment_desc::SegmentDesc;
use crate::a::segment_id::SegmentId;
use crate::c::segment_layout::SegmentLayout;
use crate::b::source_error_query::SourceErrorQuery;
use crate::f::top_k_request::TopKRequest;
use crate::c::check_slot_range::check_slot_range;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::convert::From;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::b::source_error_query::SourceErrorQuery::SlotRange;
use crate::c::max_sim_error::MaxSimError::InvalidDim;
use crate::c::max_sim_error::MaxSimError::Mismatch;
use crate::c::max_sim_error::MaxSimError::Shape;
use crate::c::max_sim_error::MaxSimError::Source;

pub(crate) fn validateMax<'a>(
    req: &TopKRequest<'a>,
    precision: DTypeD,
) -> Result<GeometryMax<'a>, MaxSimError> {
    let dim = req.dim;
    if dim == 0 {
        return Err(InvalidDim);
    }
    check_slot_range(req.src, req.segment, req.range.clone())?;
    let desc = req.docs.desc;
    if u64::from(req.range.end) > desc.entries {
        return Err(
            Source(SlotRange {
                segment: req.segment,
                start: req.range.start,
                end: req.range.end,
                slot_count: desc.entries.min(u64::from(u32::MAX)) as u32,
            }),
        );
    }
    for (index, q) in req.queries.iter().enumerate() {
        if q.len() % dim != 0 {
            return Err(Shape {
                what: "query",
                index,
                len: q.len() as u64,
                dim,
            });
        }
    }
    let tokens = req.docs.tokens;
    let dtype = tokens.dtype().map_err(|e| Mismatch(e.to_string()))?;
    if dtype != precision {
        return Err(
            Mismatch(
                format!("doc dtype {dtype:?} != precision {precision:?}"),
            ),
        );
    }
    let dims = tokens.dims();
    if dims.len() != 2 {
        return Err(
            Mismatch(
                format!("doc tensor has {} dims, expected 2", dims.len()),
            ),
        );
    }
    if dims[1] != dim {
        return Err(Mismatch(format!("doc dim {} != {dim}", dims[1])));
    }
    if !desc.offsets_valid(req.docs.offsets) {
        return Err(Mismatch("offset table invalid".to_string()));
    }
    let row_bytes = (dim as u64)
        .checked_mul(precision.size_in_bytes() as u64)
        .ok_or_else(|| Mismatch("row size overflow".to_string()))?;
    let total_rows = dims[0] as u64;
    let non_empty = req.range.start < req.range.end;
    match desc.layout {
        SegmentLayout::Fixed { stride } => {
            if stride % row_bytes != 0 {
                return Err(Shape {
                    what: "stride",
                    index: 0,
                    len: stride,
                    dim,
                });
            }
            let tokens_per_entry = stride / row_bytes;
            if non_empty {
                let needed = u64::from(req.range.end)
                    .checked_mul(tokens_per_entry)
                    .ok_or_else(|| Mismatch(
                        "row count overflow".to_string(),
                    ))?;
                if needed > total_rows {
                    return Err(
                        Mismatch(
                            format!("doc tensor has {total_rows} rows, {needed} needed"),
                        ),
                    );
                }
            }
            Ok(GeometryMax {
                bounds: Bounds::Fixed { tokens_per_entry },
            })
        }
        SegmentLayout::Variable { .. } => {
            let offsets = req.docs.offsets;
            let first = req.range.start as usize;
            let last = req.range.end as usize;
            for index in first..=last {
                if offsets[index] % row_bytes != 0 {
                    return Err(Shape {
                        what: "offset",
                        index,
                        len: offsets[index],
                        dim,
                    });
                }
            }
            if non_empty && offsets[last] / row_bytes > total_rows {
                return Err(
                    Mismatch(
                        format!(
                            "doc tensor has {total_rows} rows, {} needed", offsets[last]
                            / row_bytes
                        ),
                    ),
                );
            }
            Ok(GeometryMax {
                bounds: Bounds::Variable {
                    offsets,
                    row_bytes,
                },
            })
        }
    }
}
