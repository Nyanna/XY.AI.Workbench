use crate::a::index_op_error::IndexOpError;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn settleIndex<R>(
    outcome: Result<R, IndexOpError>,
    published: Result<usize, IndexOpError>,
) -> Result<R, IndexOpError> {
    match outcome {
        Ok(value) => published.map(|_| value),
        Err(e) => {
            if let Err(publish_error) = published {
                warn!(
                    "index_ops: publication after a failed operation: {publish_error}"
                );
            }
            Err(e)
        }
    }
}
