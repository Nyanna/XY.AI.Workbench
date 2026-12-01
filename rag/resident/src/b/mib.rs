use crate::a::mib_arenas::MIBArenas;

pub(crate) fn mib(bytes: u64) -> u64 {
    bytes / MIBArenas
}
