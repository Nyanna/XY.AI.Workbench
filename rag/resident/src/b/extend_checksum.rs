use crate::a::fnv1a64_extend::fnv1a64_extend;

/// Folds a meta extension into a core checksum. Continuing the FNV-1a state makes the result
/// equal to one pass over the core input followed by the length-prefixed extension; an empty
/// extension leaves the core checksum unchanged.
pub(crate) fn extend_checksum(core: u64, extension: &[u8]) -> u64 {
    if extension.is_empty() {
        return core;
    }
    let state = fnv1a64_extend(core, &(extension.len() as u64).to_le_bytes());
    fnv1a64_extend(state, extension)
}

#[cfg(test)]
#[path = "test/extend_checksum.rs"]
mod tests;
