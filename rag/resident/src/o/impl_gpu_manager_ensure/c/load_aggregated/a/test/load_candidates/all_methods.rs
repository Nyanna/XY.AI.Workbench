use crate::a::access_method::AccessMethod::Centroid;
use crate::a::access_method::AccessMethod::Prefix;
use crate::a::access_method::AccessMethod::Range;
use crate::a::access_method::AccessMethod::Subtree;
use crate::a::access_method::AccessMethod;

pub(crate) const ALL_METHODS: [AccessMethod; 4] = [
    Centroid,
    Prefix,
    Subtree,
    Range,
];
