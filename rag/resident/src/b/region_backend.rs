use crate::a::access_error::AccessError;
use std::fmt;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::fmt::Debug;

/// Implemented by memory domains. All methods take `&self` and may be called concurrently.
/// `offset + len` is already checked against `len()` when the backend is called.
pub(crate) trait RegionBackend: Send + Sync + Debug {
    fn len(&self) -> usize;
    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError>;
    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError>;
}
