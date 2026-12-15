use crate::a::col_vector::COL_VECTOR;
use crate::c::decode_error::DecodeError;
use crate::f::impl_format_decoder_for_parquet_decoder::a::vector_column::VectorColumn;
use crate::d::column::column;
use arrow::array::Array;
use arrow::array::FixedSizeListArray;
use arrow::array::Float16Array;
use arrow::array::RecordBatch;
use std::cmp::PartialEq;
use std::convert::Into;
use std::convert::TryFrom;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::decode_error::DecodeError::Data;

impl<'a> VectorColumn<'a> {
    pub(crate) fn new(batch: &'a RecordBatch, dimension: usize) -> Result<Self, DecodeError> {
        let list = column::<FixedSizeListArray>(batch, COL_VECTOR)?;
        if usize::try_from(list.value_length()) != Ok(dimension) {
            return Err(Data(format!(
                "vector list size {} differs from dimension {dimension}",
                list.value_length()
            )));
        }
        let values = list
            .values()
            .as_any()
            .downcast_ref::<Float16Array>()
            .ok_or_else(|| Data("vector elements are not Float16".into()))?;
        if values.null_count() > 0 {
            return Err(Data("vector elements contain nulls".into()));
        }
        Ok(VectorColumn {
            list,
            values,
            dimension,
        })
    }
}
