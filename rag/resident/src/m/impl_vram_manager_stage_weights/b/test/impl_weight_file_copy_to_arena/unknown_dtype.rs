use crate::a::layout_error::LayoutError;
use crate::c::weight_error::WeightError;
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::tests::open_err::open_err;
use crate::a::layout_error::LayoutError::UnsupportedDType;
use crate::c::weight_error::WeightError::Dtype;

#[test]
fn unknown_dtype() {
    let e = open_err(
        r#"{"a":{"dtype":"F64","shape":[1],"data_offsets":[0,8]}}"#,
        &[0; 8],
    );
    match e {
        Dtype(UnsupportedDType { dtype, source }) => {
            assert_eq!(dtype, "F64");
            assert!(source.ends_with(":a"));
        }
        other => panic!("{other:?}"),
    }
}
