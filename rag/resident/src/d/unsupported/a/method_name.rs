use crate::a::access_method::AccessMethod::Centroid;
use crate::a::access_method::AccessMethod::Prefix;
use crate::a::access_method::AccessMethod::Range;
use crate::a::access_method::AccessMethod::Subtree;
use crate::a::access_method::AccessMethod;

pub(crate) const fn method_name(m: AccessMethod) -> &'static str {
    match m {
        Centroid => "centroid",
        Prefix => "prefix",
        Subtree => "subtree",
        Range => "range",
    }
}

#[cfg(test)]
#[path = "test/method_name.rs"]
mod tests;
