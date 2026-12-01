use crate::a::index_op_error::IndexOpError;
use std::option::Option;

pub(crate) struct PublishReport {
    pub(crate) published: usize,
    pub(crate) first_error: Option<IndexOpError>,
}
