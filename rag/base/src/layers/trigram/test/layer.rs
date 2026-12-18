use std::fs::{self, File};
use std::time::Duration;

use super::TrigramLayer;
use crate::core::engine::{Engine, ExecutionMode};
use crate::core::persistence::PersistenceManager;
use crate::core::query::Query;
use crate::core::registry::LayerRegistry;

use serde_json::json;
use std::sync::Arc;

#[tokio::test]
async fn expired_cache_reindexes_same_size_edit_in_same_engine() {
    let root = tempfile::tempdir().unwrap();
    let content = root.path().join("content");
    fs::create_dir(&content).unwrap();
    let path = content.join("document.txt");
    fs::write(&path, "ordinary text\n").unwrap();
    let layer = Arc::new(TrigramLayer::new());
    let mut registry = LayerRegistry::new();
    registry.register(layer.clone()).unwrap();
    let persistence = PersistenceManager::new(Some(root.path())).unwrap();
    let engine = Engine::new(registry, persistence, ExecutionMode::Sequential);
    let mut query = Query::new();
    query.set_document_root(&content);
    query.set("query", json!("treasure"));
    assert!(engine.run_query(query.clone()).await.unwrap().0.is_empty());
    let original = fs::metadata(&path).unwrap().modified().unwrap();
    let parent = fs::metadata(&content).unwrap().modified().unwrap();
    fs::write(&path, "treasure text\n").unwrap();
    File::open(&path).unwrap().set_modified(original + Duration::from_secs(2)).unwrap();
    assert_eq!(fs::metadata(&content).unwrap().modified().unwrap(), parent);
    layer.cache.expire(&content);
    assert_eq!(engine.run_query(query).await.unwrap().0.len(), 1);
}
