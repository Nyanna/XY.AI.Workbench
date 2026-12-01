use crate::c::weight_error::WeightError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::open_err::open_err;
use std::convert::Into;
use std::ops::Fn;
use std::string::String;
use std::vec::Vec;

#[test]
fn invalid_formats() {
    let u8t = |b: u64, e: u64, s: u64| {
        format!(r#"{{"a":{{"dtype":"U8","shape":[{s}],"data_offsets":[{b},{e}]}}}}"#)
    };
    let cases: Vec<(String, Vec<u8>)> = vec![
        ("not json".into(), vec![]), (u8t(2, 1, 1), vec![0; 2]), (u8t(0, 5, 5), vec![0;
        2]), (u8t(0, 2, 3), vec![0; 2]), (u8t(0, 2, 2), vec![0; 3]), (u8t(1, 3, 2),
        vec![0; 3]),
        (r#"{"a":{"dtype":"U8","shape":[2],"data_offsets":[0,2]},"b":{"dtype":"U8","shape":[2],"data_offsets":[1,3]}}"#
        .into(), vec![0; 3],),
        (r#"{"a":{"dtype":"U8","shape":[1],"data_offsets":[0,1]},"a":{"dtype":"U8","shape":[1],"data_offsets":[1,2]}}"#
        .into(), vec![0; 2],),
    ];
    for (h, d) in cases {
        assert!(matches!(open_err(& h, & d), WeightError::InvalidFormat { .. }), "{h}");
    }
}
