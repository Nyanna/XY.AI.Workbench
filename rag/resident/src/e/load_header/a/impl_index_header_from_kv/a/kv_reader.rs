use crate::a::mismatch::Mismatch;
use std::collections::HashMap;
use std::vec::Vec;

pub(crate) struct KvReader<'a> {
    pub(crate) map: HashMap<&'a str, &'a str>,
    pub(crate) mismatches: Vec<Mismatch>,
}
