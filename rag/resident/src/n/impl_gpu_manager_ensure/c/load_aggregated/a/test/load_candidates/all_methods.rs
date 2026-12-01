use crate::a::access_method::AccessMethod;

pub(crate) const ALL_METHODS: [AccessMethod; 4] = [
    AccessMethod::Centroid,
    AccessMethod::Prefix,
    AccessMethod::Subtree,
    AccessMethod::Range,
];
