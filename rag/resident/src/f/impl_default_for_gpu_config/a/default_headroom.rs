use crate::a::mib_arenas::MIBArenas;

pub(crate) const DEFAULT_HEADROOM: u64 = 512 * MIBArenas;

#[cfg(test)]
#[path = "test/default_headroom.rs"]
mod tests;
