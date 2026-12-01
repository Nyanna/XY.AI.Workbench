use crate::a::file_meta::FileMeta;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;
use std::option::Option;
use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FileRecord {
    pub(crate) meta: FileMeta,
    /// Reference time of the iteration in which the file was recorded.
    pub(crate) reference: SystemTime,
    pub(crate) stamp: Option<Stamp>,
    pub(crate) content_hash: Option<u64>,
}
