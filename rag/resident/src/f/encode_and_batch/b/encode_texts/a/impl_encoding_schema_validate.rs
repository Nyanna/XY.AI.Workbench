use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::a::multi_vector_schema::MultiVectorSchema;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::a::encoding_error::EncodingError::InvalidSchema;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::MultiVector;

impl EncodingSchema {
    /// Checks the multi-vector schema: both lengths must be greater than zero.
    pub(crate) fn validate(&self) -> Result<(), EncodingError> {
        if let MultiVector(mv) = self {
            if mv.max_query_len == 0 {
                return Err(InvalidSchema {
                    reason: "max_query_len must be greater than zero".to_string(),
                });
            }
            if mv.max_document_len == 0 {
                return Err(InvalidSchema {
                    reason: "max_document_len must be greater than zero".to_string(),
                });
            }
        }
        Ok(())
    }
}
