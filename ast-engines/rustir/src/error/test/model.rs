use super::*;
use super::RustirError::Usage;

#[test]
fn result_preserves_the_concrete_error() {
    let result: RustirResult<()> = Err(Usage("bad argument".into()));
    let error: &dyn Error = result.as_ref().unwrap_err();
    assert!(matches!(error.downcast_ref::<RustirError>(), Some(Usage(message)) if message == "bad argument"));
}
