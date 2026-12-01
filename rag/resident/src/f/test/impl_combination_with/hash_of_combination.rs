use crate::c::combination::Combination;
use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

pub(crate) fn hash_ofCombination(c: &Combination) -> u64 {
    let mut h = DefaultHasher::new();
    c.hash(&mut h);
    h.finish()
}
