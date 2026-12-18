use std::fs::{create_dir, metadata, write, File};
use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use tempfile::tempdir;

use crate::core::engine::Engine;
use crate::core::engine::ExecutionMode::Sequential;
use crate::core::persistence::PersistenceManager;
use crate::core::query::Query;
use crate::core::registry::LayerRegistry;

use super::TrigramLayer;

#[tokio::test]
async fn expired_cache_reindexes_same_size_edit_in_same_engine() {
    let root = tempdir().unwrap();
    let content = root.path().join("content");
    create_dir(&content).unwrap();
    let path = content.join("document.txt");
    write(&path, "ordinary text\n").unwrap();
    let layer = Arc::new(TrigramLayer::new());
    let mut registry = LayerRegistry::new();
    registry.register(layer.clone()).unwrap();
    let persistence = PersistenceManager::new(Some(root.path())).unwrap();
    let engine = Engine::new(registry, persistence, Sequential);
    let mut query = Query::new();
    query.set_document_root(&content);
    query.set("query", json!("treasure"));
    assert!(engine.run_query(query.clone()).await.unwrap().0.is_empty());
    let original = metadata(&path).unwrap().modified().unwrap();
    let parent = metadata(&content).unwrap().modified().unwrap();
    write(&path, "treasure text\n").unwrap();
    File::open(&path).unwrap().set_modified(original + Duration::from_secs(2)).unwrap();
    assert_eq!(metadata(&content).unwrap().modified().unwrap(), parent);
    layer.cache.expire(&content);
    assert_eq!(engine.run_query(query).await.unwrap().0.len(), 1);
}
