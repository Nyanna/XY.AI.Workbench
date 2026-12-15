use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use std::borrow::ToOwned;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::weight_error::WeightError::NotFound;

impl WeightFile {
    /// Zero-copy slice into the mapping.
    pub(crate) fn raw_bytes(&self, name: &str) -> Result<&[u8], WeightError> {
        let info = self
            .info(name)
            .ok_or_else(|| NotFound {
                name: name.to_owned(),
            })?;
        Ok(self.bytes_of(info))
    }
}
