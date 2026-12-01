use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
#[cfg(test)]
use crate::c::impl_budget_from_query::tests::mock_arenas::MockArenas;
use std::clone::Clone;
use std::result::Result;
use std::string::String;

impl MemoryQuery for MockArenas {
    fn query(&self) -> Result<MemInfo, String> {
        self.0.clone()
    }
}
