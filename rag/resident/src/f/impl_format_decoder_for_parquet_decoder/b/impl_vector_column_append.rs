use crate::c::decode_error::DecodeError::Data;
use crate::c::decode_error::DecodeError;
use crate::f::impl_format_decoder_for_parquet_decoder::a::vector_column::VectorColumn;
use std::convert::Into;
use std::convert::TryFrom;
use std::iter::Extend;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl<'a> VectorColumn<'a> {
    pub(crate) fn append(&self, row: usize, out: &mut Vec<u8>) -> Result<(), DecodeError> {
        let offset = usize::try_from(self.list.value_offset(row))
            .map_err(|_| Data("negative vector offset".into()))?;
        let end = offset
            .checked_add(self.dimension)
            .ok_or_else(|| Data("vector offset overflow".into()))?;
        let elements = self
            .values
            .values()
            .get(offset..end)
            .ok_or_else(|| Data(format!("vector at row {row} is out of range")))?;
        out.extend(elements.iter().flat_map(|v| v.to_bits().to_le_bytes()));
        Ok(())
    }
}
