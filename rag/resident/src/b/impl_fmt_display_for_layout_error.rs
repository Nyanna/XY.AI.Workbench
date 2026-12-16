use crate::a::layout_error::LayoutError::DimOutOfRange;
use crate::a::layout_error::LayoutError::NarrowOutOfRange;
use crate::a::layout_error::LayoutError::RankMismatch;
use crate::a::layout_error::LayoutError::UnsupportedDType;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::layout_error::LayoutError;
use std::fmt;

impl Display for LayoutError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            UnsupportedDType { dtype, source } => {
                write!(f, "nicht unterstützter Datentyp: {dtype} (Quelle: {source})")
            }
            RankMismatch {
                shape_rank,
                strides_rank,
            } => write!(
                f,
                "rank mismatch: shape rank {shape_rank}, strides rank {strides_rank}"
            ),
            DimOutOfRange { dim, rank } => {
                write!(f, "dimension {dim} out of range for rank {rank}")
            }
            NarrowOutOfRange {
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
