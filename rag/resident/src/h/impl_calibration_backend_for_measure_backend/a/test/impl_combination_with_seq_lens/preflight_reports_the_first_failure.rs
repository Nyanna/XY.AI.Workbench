use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
#[cfg(test)]
use crate::h::impl_calibration_backend_for_measure_backend::a::impl_combination_with_seq_lens::tests::no_precision::no_precision;
use crate::e::preflight::preflight;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn preflight_reports_the_first_failure() {
    let ok = Combination::new().with(crate::c::batch_size_capability::batch_sizeCapability(), "3").unwrap();
    assert_eq!(preflight(& ok, 6, no_precision), Ok((3, ())));
    assert_eq!(preflight(& Combination::new(), 6, no_precision), Ok((6, ())));
    assert_eq!(preflight(& Combination::new(), 4, no_precision), Ok((4, ())));
    let both = Combination::new()
        .with(crate::c::batch_size_capability::batch_sizeCapability(), "0")
        .unwrap()
        .with_seq_lens(vec![2, 0]);
    let text = preflight(&both, 6, |_| Err::<(), _>("precision".to_string()))
        .unwrap_err();
    assert!(text.contains("sequence length"));
    let bad_batch = Combination::new().with(crate::c::batch_size_capability::batch_sizeCapability(), "0").unwrap();
    let text = preflight(&bad_batch, 6, |_| Err::<(), _>("precision".to_string()))
        .unwrap_err();
    assert!(text.contains("batch size"));
    let too_large = Combination::new().with(crate::c::batch_size_capability::batch_sizeCapability(), "7").unwrap();
    assert!(preflight(& too_large, 6, no_precision).is_err());
    let text = preflight(&ok, 6, |_| Err::<(), _>("precision".to_string())).unwrap_err();
    assert_eq!(text, "precision");
}
