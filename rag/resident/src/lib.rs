#![allow(unused_imports)]

#[macro_use]
pub(crate) mod a;
pub(crate) mod b;
pub(crate) mod c;
pub(crate) mod d;
pub(crate) mod e;
pub(crate) mod f;
pub(crate) mod g;
pub(crate) mod h;
pub(crate) mod i;
pub(crate) mod j;
pub(crate) mod k;
pub(crate) mod l;
pub(crate) mod m;
pub(crate) mod n;
pub(crate) mod o;
pub(crate) mod p;
pub(crate) mod q;
pub(crate) mod r;
pub(crate) mod s;

pub use a::chunking_config::ChunkingConfig;
pub use a::device_class::DeviceClass;
pub use a::device_selection::DeviceSelection;
pub use a::precision::Precision;
pub use a::resident_error::ResidentError;
pub use a::tree_filter::TreeFilter;
pub use b::resident_config::ResidentConfig;
pub use q::resident::Resident;
pub use r::impl_resident_index_tree::a::index_report::IndexReport;
pub use r::impl_resident_search::a::search_hit::SearchHit;
pub use r::impl_resident_stats::a::op_class::OpClass;
pub use r::impl_resident_stats::b::device_stats::DeviceStats;

#[cfg(test)]
#[path = "test/lib.rs"]
mod tests;
