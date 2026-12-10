use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;
use std::collections::HashMap;
use std::default::Default;
use std::sync::Mutex;

/// Squared norms of the documents of a mirror, by the stamp of the vector they were taken from.
/// The GPU kernel yields dot products only; cosine and euclidean scores need the norms.
#[derive(Default)]
pub(crate) struct NormCache {
    pub(crate) norms: Mutex<HashMap<EntryId, (Stamp, f32)>>,
}
