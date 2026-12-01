use crate::a::pool_norm_error::PoolNormError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_displayPooling() {
    assert_eq!(
        PoolNormError::ZeroDimension.to_string(), "dimension muss größer als 0 sein"
    );
    assert_eq!(
        PoolNormError::UnsupportedPooling("Cls".into()).to_string(),
        "nicht unterstütztes Pooling: Cls"
    );
}
