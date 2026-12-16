use crate::a::addr::Addr;

pub(crate) fn fill_for(addr: Addr) -> u8 {
    (addr.0 % 251) as u8
}
