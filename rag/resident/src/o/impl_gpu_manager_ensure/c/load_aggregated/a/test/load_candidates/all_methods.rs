use crate::a::access_method::AccessMethod;

pub(crate) const ALL_METHODS: [AccessMethod; 4] = [
    Centroid,
    Prefix,
    Subtree,
    Range,
];
