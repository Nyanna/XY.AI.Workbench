use crate::c::resolve_error::ResolveError::Unsupported;
use crate::a::access_method::AccessMethod;
use crate::c::resolve_error::ResolveError;
use crate::d::unsupported::a::method_name::method_name;
use std::string::ToString;

pub(crate) fn unsupported(m: AccessMethod) -> ResolveError {
    Unsupported {
        method: method_name(m).to_string(),
    }
}
