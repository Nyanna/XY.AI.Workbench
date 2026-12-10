use crate::c::decode_error::DecodeError;
use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::vec::Vec;

#[test]
fn garbled_files_never_panic() {
    let bytes = write_fileParquet(8, &rows(8), 3);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    let len = bytes.len();
    let positions: Vec<usize> = (len.saturating_sub(160)..len)
        .chain((0..len).step_by(len / 120 + 1))
        .collect();
    for pos in positions {
        for mask in [0xffu8, 0x01, 0x80] {
            let mut garbled = bytes.clone();
            garbled[pos] ^= mask;
            let _ = d.read_header(&garbled);
            let _ = d.read_info(&garbled);
            let _ = d.read_ids_stamps(&garbled, &info);
            let _ = d.decode_rows(&garbled, &info, 0, 8);
            let _ = d.decode_rows(&garbled, &info, 3, 5);
            let _ = d.verify(&garbled, &info);
            let _ = d.read_stored_checksums(&garbled);
        }
    }
    for junk in [&b""[..], b"PAR1", b"PAR1PAR1", &[0u8; 100], &[0xffu8; 100]] {
        assert!(d.read_info(junk).is_err());
        assert!(d.verify(junk, & info).is_err());
    }
}
