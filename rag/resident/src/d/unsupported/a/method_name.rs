use crate::a::access_method::AccessMethod;

pub(crate) const fn method_name(m: AccessMethod) -> &'static str {
    match m {
        AccessMethod::Centroid => "centroid",
        AccessMethod::Prefix => "prefix",
        AccessMethod::Subtree => "subtree",
        AccessMethod::Range => "range",
    }
}

#[cfg(test)]
#[path = "test/method_name.rs"]
mod tests;
