#[cfg(test)]
use crate::b::impl_d_type_to_safetensors::tests::all_layout::ALLLayout;
use crate::a::d_type::DType;
use crate::a::layout_error::LayoutError;
use std::borrow::ToOwned;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn safetensors_roundtrip_and_errors() {
    for d in ALLLayout {
        assert_eq!(DType::from_safetensors(d.to_safetensors(), "x"), Ok(d));
    }
    for bad in ["F64", "I32", "I16", "I8", "U16", "U64", "BOOL", "F8_E4M3", "", "f32"] {
        let err = DType::from_safetensors(bad, "m.safetensors:w").unwrap_err();
        assert_eq!(
            err,
            LayoutError::UnsupportedDType {
                dtype: bad.to_owned(),
                source: "m.safetensors:w".to_owned()
            }
        );
    }
    let msg = DType::from_safetensors("F64", "a").unwrap_err().to_string();
    assert_eq!(msg, "nicht unterstützter Datentyp: F64 (Quelle: a)");
}
