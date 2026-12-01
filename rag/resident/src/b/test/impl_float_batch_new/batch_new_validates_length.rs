use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn batch_new_validates_length() {
    assert!(FloatBatch::new(2, 3, vec![0.0; 6]).is_ok());
    assert!(
        matches!(FloatBatch::new(2, 3, vec![0.0; 5]), Err(ComputeError::Mismatch(_)))
    );
    assert_eq!(FloatBatch::new(usize::MAX, 2, Vec::new()), Err(ComputeError::Overflow));
}
