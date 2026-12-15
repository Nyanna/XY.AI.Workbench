use crate::a::d_type_d::DTypeD;
use crate::a::device_kind::DeviceKind;
use crate::b::scoring_dtypes::scoring_dtypes;

/// True iff `dtype` is in `scoring_dtypes(kind)`.
pub(crate) fn has_scoring_kernel(kind: DeviceKind, dtype: DTypeD) -> bool {
    scoring_dtypes(kind).contains(&dtype)
}
