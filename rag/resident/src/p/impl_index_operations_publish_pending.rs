use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::b::publish_report::PublishReport;
use crate::a::lock::lock;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl IndexOperations {
    pub(crate) fn publish_pending(&self) -> Result<usize, IndexOpError> {
        let _publish = lock(&self.publish);
        let report = self.publish_drained();
        match report.first_error {
            Some(e) => Err(e),
            None => Ok(report.published),
        }
    }
}
