use crate::j::manifest_store::ManifestStore;
use crate::a::store_config::StoreConfig;
use std::default::Default;

pub(crate) fn storeManifest() -> ManifestStore {
    ManifestStore::new(StoreConfig::default())
}
