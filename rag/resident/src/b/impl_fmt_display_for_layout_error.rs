use crate::a::layout_error::LayoutError;
use std::fmt;

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::UnsupportedDType { dtype, source } => {
                write!(f, "nicht unterstützter Datentyp: {dtype} (Quelle: {source})")
            }
            LayoutError::RankMismatch {
                shape_rank,
                strides_rank,
            } => write!(
                f,
                "rank mismatch: shape rank {shape_rank}, strides rank {strides_rank}"
            ),
            LayoutError::DimOutOfRange { dim, rank } => {
                write!(f, "dimension {dim} out of range for rank {rank}")
            }
            LayoutError::NarrowOutOfRange {
                dim,
                start,
                len,
                size,
            } => write!(
                f,
                "narrow out of range: dim {dim}, start {start}, len {len}, size {size}"
            ),
        }
    }
}
