use std::error::Error;
use crate::a::checksum_mismatch::ChecksumMismatch;

impl Error for ChecksumMismatch {}
