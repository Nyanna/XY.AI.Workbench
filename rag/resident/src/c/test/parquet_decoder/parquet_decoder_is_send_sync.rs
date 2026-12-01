use crate::c::parquet_decoder::ParquetDecoder;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn parquet_decoder_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<ParquetDecoder>();
}
