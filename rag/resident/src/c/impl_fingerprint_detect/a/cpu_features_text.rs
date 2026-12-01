use crate::a::cpu_features::CpuFeatures;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

pub(crate) fn cpu_features_text(f: CpuFeatures) -> String {
    [(f.avx2, "avx2"), (f.f16c, "f16c"), (f.fma, "fma"), (f.vnni, "vnni")]
        .iter()
        .filter(|(set, _)| *set)
        .map(|(_, name)| *name)
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
#[path = "test/cpu_features_text.rs"]
mod tests;
