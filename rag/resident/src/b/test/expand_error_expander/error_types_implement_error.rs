use std::error::Error;
use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;

#[test]
fn error_types_implement_error() {
    fn assert_error<E: Error>() {}
    assert_error::<ExpandErrorExpander>();
    assert_error::<ConfigError>();
}
